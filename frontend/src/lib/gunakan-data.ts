"use client";

import { useCallback, useEffect, useState } from "react";
import { api, pesanGalat } from "./api";

/** Ambil data GET sederhana dengan status memuat/galat dan fungsi muat ulang. */
export function useData<T>(jalur: string | null) {
  const [data, setData] = useState<T | null>(null);
  const [galat, setGalat] = useState<string | null>(null);
  const [memuat, setMemuat] = useState(true);
  const [kunci, setKunci] = useState(0);

  useEffect(() => {
    if (!jalur) return;
    let batal = false;
    api
      .get<T>(jalur)
      .then((d) => {
        if (!batal) {
          setData(d);
          setGalat(null);
        }
      })
      .catch((e) => !batal && setGalat(pesanGalat(e)))
      .finally(() => !batal && setMemuat(false));
    return () => {
      batal = true;
    };
  }, [jalur, kunci]);

  const muatUlang = useCallback(() => setKunci((k) => k + 1), []);
  return { data, setData, galat, memuat, muatUlang };
}
