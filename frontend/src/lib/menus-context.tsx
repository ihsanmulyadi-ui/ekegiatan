"use client";

import { createContext, useContext, useEffect, useState, type ReactNode } from "react";
import { api } from "./api";

export interface Menu {
  id: string;
  label: string;
  path: string | null;
  icon: string | null;
  children: Menu[];
}

const MenusContext = createContext<{ menus: Menu[]; memuat: boolean }>({ menus: [], memuat: true });

export function MenusProvider({ children }: { children: ReactNode }) {
  const [menus, setMenus] = useState<Menu[]>([]);
  const [memuat, setMemuat] = useState(true);
  useEffect(() => {
    api
      .get<Menu[]>("/api/menus")
      .then(setMenus)
      .catch(() => setMenus([]))
      .finally(() => setMemuat(false));
  }, []);
  return <MenusContext.Provider value={{ menus, memuat }}>{children}</MenusContext.Provider>;
}

export const useMenus = () => useContext(MenusContext);
