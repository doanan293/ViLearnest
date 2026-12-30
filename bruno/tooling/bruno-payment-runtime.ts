import Stripe from "stripe";
import { buildBrunoPaymentWebhookRuntime, type WebhookInput } from "./bruno-payment-webhook.js";
import { withDatabase } from "./fixtures/database.js";
import { recordResource } from "./fixtures/resources.js";
import { makeEmail } from "./fixtures/run-identity.js";
import { readRunManifest } from "./fixtures/run-store.js";
import type { OwnedResource, RunManifest, RunRef } from "./fixtures/types.js";

export type BrunoPaymentEventVariant =
  "paid" | "unpaid" | "wrong-owner" | "wrong-course" | "missing-metadata" | "unknown-enrollment";
type PaymentRuntimeResource = Extract<
  OwnedResource,
  { kind: "stripe-customer" | "stripe-session" }
>;

const stripeSecretKey = process.env.STRIPE_SECRET_KEY?.trim() || "sk_test_missing";
const paymentStripe = new Stripe(stripeSecretKey);

type PaymentRuntimeEnv = Record<string, string | undefined>;

export function getBrunoPaymentWebhookSecret(env: PaymentRuntimeEnv = process.env) {
  const webhookSecret = env.STRIPE_WEBHOOK_SECRET?.trim();
  if (!webhookSecret || webhookSecret === "mock-webhook-secret") {
    throw new Error(
      "STRIPE_WEBHOOK_SECRET must be configured before exporting Bruno payment webhook runtime values",
    );
  }
  return webhookSecret;
}

type PaymentRow = {
  stripeCustomerId: string | null;
  id: string;
  status: string;
  amountMinor: number;
};

async function readRunPaymentState(ref: RunRef) {
  if (ref.suite !== "payment") throw new Error("payment helpers require the payment suite");
  const manifest = await readRunManifest(ref);
  if (manifest?.status !== "active") throw new Error("active payment run was not found");
  const userId = manifest.actors.learnerA.id;
  const courseId = manifest.ids.pendingCourse;
  if (!courseId) throw new Error("payment course fixture is missing");
  const [row] = await withDatabase(
    (database) => database<PaymentRow[]>`
      SELECT u."stripeCustomerId", e.id, e.status, e."amountMinor"
      FROM "user" u JOIN "Enrollment" e ON e."userId" = u.id
      WHERE u.id = ${userId} AND e."courseId" = ${courseId}`,
  );
  if (!row?.stripeCustomerId)
    throw new Error("payment actor has no Stripe customer after checkout initiation");
  if (row.status !== "Pending") throw new Error("payment enrollment is not pending");
  return {
    userId,
    learnerBId: manifest.actors.learnerB.id,
    courseId,
    wrongCourseId: manifest.ids.activeCourse ?? "",
    enrollmentId: row.id,
    amountMinor: row.amountMinor,
    stripeCustomerId: row.stripeCustomerId,
  };
}

export async function buildRunPaymentEvent(
  ref: RunRef,
  variant: BrunoPaymentEventVariant,
  env: PaymentRuntimeEnv = process.env,
) {
  const state = await readRunPaymentState(ref);
  const runId = ref.runId.replaceAll("-", "");
  const input = {
    stripeCustomerId: state.stripeCustomerId,
    enrollmentId: state.enrollmentId,
    userId: state.userId,
    courseId: state.courseId,
    amountTotal: state.amountMinor,
    eventId: `evt_bruno_${runId}_${variant.replaceAll("-", "_")}`,
    sessionId: `cs_test_bruno_${runId}_${variant.replaceAll("-", "_")}`,
  };
  const { userId, courseId, enrollmentId } = state;
  // What each variant changes in an event that would give access.
  const changes = {
    paid: {},
    unpaid: { paymentStatus: "unpaid" },
    "wrong-owner": { metadata: { userId: state.learnerBId, courseId, enrollmentId } },
    "wrong-course": { metadata: { userId, courseId: state.wrongCourseId, enrollmentId } },
    "missing-metadata": { metadata: { userId } },
    "unknown-enrollment": { enrollmentId: `missing-${runId}` },
  } satisfies Record<BrunoPaymentEventVariant, Partial<WebhookInput>>;
  const variantInput: WebhookInput = { ...input, ...changes[variant] };
  const runtime = buildBrunoPaymentWebhookRuntime(variantInput, getBrunoPaymentWebhookSecret(env));
  return { payload: runtime.paymentWebhookPayload, signature: runtime.paymentWebhookSignature };
}

/** Whether a session was created for this learner and course, and an enrollment, by the API. */
function isRunSession(session: Stripe.Checkout.Session, userId: string, courseId?: string) {
  const { metadata } = session;
  return (
    metadata?.userId === userId && metadata.courseId === courseId && Boolean(metadata.enrollmentId)
  );
}

export async function trackRunPaymentSession(ref: RunRef, sessionId: string) {
  if (!/^cs_test_[A-Za-z0-9_]+$/.test(sessionId))
    throw new Error("Stripe checkout session ID is invalid");
  const state = await readRunPaymentState(ref);
  const session = await paymentStripe.checkout.sessions.retrieve(sessionId);
  const customerId = session.customer;
  if (
    typeof customerId !== "string" ||
    customerId !== state.stripeCustomerId ||
    !isRunSession(session, state.userId, state.courseId) ||
    session.metadata?.enrollmentId !== state.enrollmentId
  ) {
    throw new Error("Stripe checkout session does not belong to this payment run");
  }
  await recordResource(ref, { kind: "stripe-customer", id: customerId });
  await recordResource(ref, { kind: "stripe-session", id: session.id });
  return { customerId, sessionId: session.id };
}

export async function cleanupRunPaymentResource(
  ref: RunRef,
  resource: PaymentRuntimeResource,
): Promise<"deleted" | "retained"> {
  const manifest = await readRunManifest(ref);
  if (
    !manifest ||
    manifest.status === "cleaned" ||
    !manifest.resources.some((entry) => entry.kind === resource.kind && entry.id === resource.id)
  ) {
    throw new Error("Stripe resource is not registered to this run");
  }

  if (resource.kind === "stripe-session") {
    const session = await paymentStripe.checkout.sessions.retrieve(resource.id);
    if (!isRunSession(session, manifest.actors.learnerA.id, manifest.ids.pendingCourse))
      throw new Error("Stripe checkout session is not owned by this run");
    // Stripe never deletes a session; an open one can only be closed.
    if (session.status === "open") await paymentStripe.checkout.sessions.expire(resource.id);
    return "retained";
  }

  const deleted = await paymentStripe.customers.del(resource.id);
  return deleted.deleted ? "deleted" : "retained";
}

async function discoverSessions(
  stripe: Stripe,
  customer: string,
  isOwned: (session: Stripe.Checkout.Session) => boolean,
): Promise<OwnedResource[]> {
  const sessions: OwnedResource[] = [];
  for await (const session of stripe.checkout.sessions.list({ customer, limit: 100 })) {
    if (!isOwned(session)) throw new Error("payment session metadata does not match the owned run");
    sessions.push({ kind: "stripe-session", id: session.id });
  }
  return sessions;
}

export async function discoverRunPaymentResources(
  ref: RunRef,
  manifest: RunManifest,
  stripe: Stripe = paymentStripe,
): Promise<OwnedResource[]> {
  if (ref.suite !== "payment") throw new Error("payment discovery requires the payment suite");
  if (stripe === paymentStripe && !stripeSecretKey.startsWith("sk_test_"))
    throw new Error("payment cleanup requires Stripe test credentials");
  const actor = manifest.actors.learnerA;
  const email = makeEmail(ref, "learnerA");
  if (actor.email !== email) throw new Error("payment email is not run-owned");
  const isOwned = (session: Stripe.Checkout.Session) =>
    isRunSession(session, actor.id, manifest.ids.pendingCourse);
  const resources: OwnedResource[] = [];
  // Exact email plus product metadata recovers even a customer created before its DB link was saved.
  for await (const customer of stripe.customers.list({ email, limit: 100 })) {
    if (customer.metadata?.userId !== actor.id || customer.email !== email)
      throw new Error("payment customer metadata does not match the owned actor");
    resources.push({ kind: "stripe-customer", id: customer.id });
    resources.push(...(await discoverSessions(stripe, customer.id, isOwned)));
  }
  return resources;
}
