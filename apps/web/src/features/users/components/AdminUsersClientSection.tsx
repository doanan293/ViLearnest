"use client";

import { useFormatter, useTranslations } from "next-intl";
import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { Link } from "@/i18n/navigation";
import { avatarUrl } from "@/lib/avatar-url";
import { useAdminUsersQuery } from "../hooks/use-admin-users-query";

const DATE = { day: "numeric", month: "numeric", year: "numeric" } as const;

export function AdminUsersClientSection() {
  const t = useTranslations("users");
  const format = useFormatter();
  const { data: users = [] } = useAdminUsersQuery();

  return (
    <div className="overflow-hidden rounded-md border">
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead>{t("user")}</TableHead>
            <TableHead>{t("role")}</TableHead>
            <TableHead>{t("phone")}</TableHead>
            <TableHead>{t("phoneStatus")}</TableHead>
            <TableHead>{t("created")}</TableHead>
            <TableHead className="text-right">{t("action")}</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {users.map((user) => (
            <TableRow key={user.id}>
              <TableCell>
                <div className="flex items-center gap-3">
                  <Avatar className="size-9 rounded-lg">
                    <AvatarImage src={avatarUrl(user.image, user.email)} alt={user.name} />
                    <AvatarFallback className="rounded-lg">
                      {user.name.charAt(0).toUpperCase()}
                    </AvatarFallback>
                  </Avatar>
                  <div>
                    <div className="font-medium">{user.name}</div>
                    <div className="text-muted-foreground text-sm">{user.email}</div>
                  </div>
                </div>
              </TableCell>
              <TableCell>{t(`roles.${user.role}`)}</TableCell>
              <TableCell>{user.phoneNumber ?? "-"}</TableCell>
              <TableCell>
                <Badge variant={user.phoneVerified ? "default" : "secondary"}>
                  {user.phoneVerified ? t("verified") : t("unverified")}
                </Badge>
              </TableCell>
              <TableCell>{format.dateTime(new Date(user.createdAt), DATE)}</TableCell>
              <TableCell className="text-right">
                <Button asChild variant="outline" size="sm">
                  <Link href={`/admin/users/${user.id}/profile`}>{t("edit")}</Link>
                </Button>
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
}
