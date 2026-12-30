import { notFound } from "next/navigation";

/** An address that no page has still gets the 404 page of its language. */
export default function UnknownPage() {
  notFound();
}
