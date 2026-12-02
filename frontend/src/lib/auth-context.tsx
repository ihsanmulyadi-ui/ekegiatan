"use client";

import { createContext, useContext, useEffect, useState, type ReactNode } from "react";
import { api, pesanGalat } from "./api";

export interface Profil {
  id: string;
  nik: string;
  username: string;
  nama: string;
  jabatan: { kode: string; nama: string }[];
  izin: string[];
  menyamar: boolean;
}

interface NilaiAuth {
  profil: Profil | null;
  memuat: boolean;
  galat: string | null;
  punya: (izin: string) => boolean;
}

const AuthContext = createContext<NilaiAuth>({
  profil: null,
  memuat: true,
  galat: null,
  punya: () => false,
});

export function AuthProvider({ children }: { children: ReactNode }) {
  const [profil, setProfil] = useState<Profil | null>(null);
  const [memuat, setMemuat] = useState(true);
  const [galat, setGalat] = useState<string | null>(null);

  useEffect(() => {
    let batal = false;
    api
      .get<Profil>("/api/auth/me")
      .then((p) => !batal && setProfil(p))
      .catch((e) => !batal && setGalat(pesanGalat(e)))
      .finally(() => !batal && setMemuat(false));
    return () => {
      batal = true;
    };
  }, []);

  const punya = (izin: string) => !!profil?.izin.includes(izin);
  return <AuthContext.Provider value={{ profil, memuat, galat, punya }}>{children}</AuthContext.Provider>;
}

export const useAuth = () => useContext(AuthContext);
