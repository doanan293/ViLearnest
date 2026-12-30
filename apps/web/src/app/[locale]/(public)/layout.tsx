import type { ReactNode } from "react";
import { Navbar } from "@/components/navigation/Navbar";
import { AccountMenu } from "@/features/auth";

export default function LayoutPublic({ children }: { children: ReactNode }) {
  return (
    <div>
      <Navbar account={<AccountMenu />} />
      <main className="container mx-auto px-4 md:px-6 lg:px-8 mb-32">{children}</main>
    </div>
  );
}
