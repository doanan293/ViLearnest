import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { NextIntlClientProvider } from "next-intl";
import { AdminUsersClientSection } from "@/features/users/components/AdminUsersClientSection";
import { queryKeys } from "@/lib/query-keys";
import en from "@/messages/en.json";
import vi from "@/messages/vi.json";

const user = {
  id: "user-1",
  name: "An",
  email: "an@example.com",
  image: null,
  role: "user",
  phoneNumber: null,
  phoneVerified: false,
  createdAt: "2026-01-31T20:00:00.000Z",
};

// The server and the browser must write the same date, whatever clock and language each one has.
it.each([
  ["en", en, "2/1/2026"],
  ["vi", vi, "1/2/2026"],
])("writes the date of the page's language and time zone in %s", (locale, messages, date) => {
  const queryClient = new QueryClient({ defaultOptions: { queries: { staleTime: Infinity } } });
  queryClient.setQueryData(queryKeys.admin.users.list(), [user]);

  render(
    <NextIntlClientProvider locale={locale} messages={messages} timeZone="Asia/Ho_Chi_Minh">
      <QueryClientProvider client={queryClient}>
        <AdminUsersClientSection />
      </QueryClientProvider>
    </NextIntlClientProvider>,
  );

  expect(screen.getByText(date)).toBeInTheDocument();
});
