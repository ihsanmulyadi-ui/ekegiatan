"use client";

import { Kerangka } from "@/components/kerangka";
import { AuthProvider } from "@/lib/auth-context";
import { MenusProvider } from "@/lib/menus-context";
import { NotificationsProvider } from "@/lib/notifications-context";

export default function LayoutDasbor({ children }: { children: React.ReactNode }) {
  return (
    <AuthProvider>
      <MenusProvider>
        <NotificationsProvider>
          <Kerangka>{children}</Kerangka>
        </NotificationsProvider>
      </MenusProvider>
    </AuthProvider>
  );
}
