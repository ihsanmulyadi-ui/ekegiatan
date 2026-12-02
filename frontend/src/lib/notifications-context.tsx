"use client";

import { createContext, useCallback, useContext, useEffect, useState, type ReactNode } from "react";
import { api } from "./api";

export interface Notif {
  id: string;
  kind: string;
  title: string;
  body: string | null;
  link: string | null;
  is_read: boolean;
  created_at: string;
}

interface NilaiNotif {
  daftar: Notif[];
  belum: number;
  muatUlang: () => Promise<void>;
  baca: (id: string) => Promise<void>;
  bacaSemua: () => Promise<void>;
  hapus: (id: string) => Promise<void>;
}

const NotifContext = createContext<NilaiNotif>({
  daftar: [],
  belum: 0,
  muatUlang: async () => {},
  baca: async () => {},
  bacaSemua: async () => {},
  hapus: async () => {},
});

const JEDA_MS = 60_000;

export function NotificationsProvider({ children }: { children: ReactNode }) {
  const [daftar, setDaftar] = useState<Notif[]>([]);
  const [belum, setBelum] = useState(0);

  const muatUlang = useCallback(async () => {
    try {
      const r = await api.get<{ data: Notif[]; belum_dibaca: number }>("/api/notifications");
      setDaftar(r.data);
      setBelum(r.belum_dibaca);
    } catch {
      /* lonceng tidak boleh mengganggu halaman */
    }
  }, []);

  useEffect(() => {
    const mulai = setTimeout(() => void muatUlang(), 0);
    const t = setInterval(() => {
      if (document.visibilityState === "visible") void muatUlang();
    }, JEDA_MS);
    return () => {
      clearTimeout(mulai);
      clearInterval(t);
    };
  }, [muatUlang]);

  const baca = async (id: string) => {
    await api.post(`/api/notifications/${id}/baca`);
    await muatUlang();
  };
  const bacaSemua = async () => {
    await api.post("/api/notifications/baca-semua");
    await muatUlang();
  };
  const hapus = async (id: string) => {
    await api.hapus(`/api/notifications/${id}`);
    await muatUlang();
  };

  return (
    <NotifContext.Provider value={{ daftar, belum, muatUlang, baca, bacaSemua, hapus }}>
      {children}
    </NotifContext.Provider>
  );
}

export const useNotifikasi = () => useContext(NotifContext);
