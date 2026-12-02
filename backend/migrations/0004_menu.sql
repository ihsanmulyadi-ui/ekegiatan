-- Menu samping modul (path relatif terhadap base path /kegiatan)
INSERT INTO inti.dictionary (key, id_text, en_text, category) VALUES
  ('menu.kegiatan.dasbor',     'Dasbor',            'Dashboard',          'menu'),
  ('menu.kegiatan.daftar',     'Kegiatan',          'Activities',         'menu'),
  ('menu.kegiatan.baru',       'Ajukan Kegiatan',   'New Activity',       'menu'),
  ('menu.kegiatan.beban',      'Beban Panitia',     'Committee Workload', 'menu'),
  ('menu.kegiatan.pengaturan', 'Pengaturan',        'Settings',           'menu'),
  ('menu.kegiatan.posisi',     'Posisi Panitia',    'Committee Roles',    'menu'),
  ('menu.kegiatan.jenjang',    'Jenjang Penyetuju', 'Approver Levels',    'menu'),
  ('menu.kegiatan.batas',      'Batas Beban',       'Workload Limits',    'menu')
ON CONFLICT (key) DO NOTHING;

INSERT INTO inti.menus (id, label_key, parent_id, path, icon, sort_order, is_active, modul) VALUES
  ('6b1c0a00-0000-4000-8000-000000000001', 'menu.kegiatan.dasbor',     NULL, '/dashboard',                     'LayoutDashboard', 10, true, 'kegiatan'),
  ('6b1c0a00-0000-4000-8000-000000000002', 'menu.kegiatan.daftar',     NULL, '/dashboard/kegiatan',            'CalendarCheck',   20, true, 'kegiatan'),
  ('6b1c0a00-0000-4000-8000-000000000003', 'menu.kegiatan.baru',       NULL, '/dashboard/kegiatan/baru',       'FilePlus',        30, true, 'kegiatan'),
  ('6b1c0a00-0000-4000-8000-000000000004', 'menu.kegiatan.beban',      NULL, '/dashboard/beban',               'Users',           40, true, 'kegiatan'),
  ('6b1c0a00-0000-4000-8000-000000000005', 'menu.kegiatan.pengaturan', NULL, NULL,                             'Settings',        50, true, 'kegiatan')
ON CONFLICT (id) DO UPDATE SET label_key = EXCLUDED.label_key, path = EXCLUDED.path, icon = EXCLUDED.icon,
  sort_order = EXCLUDED.sort_order, is_active = EXCLUDED.is_active, modul = EXCLUDED.modul;

INSERT INTO inti.menus (id, label_key, parent_id, path, icon, sort_order, is_active, modul) VALUES
  ('6b1c0a00-0000-4000-8000-000000000006', 'menu.kegiatan.posisi',  '6b1c0a00-0000-4000-8000-000000000005', '/dashboard/pengaturan/posisi',      'ListOrdered', 51, true, 'kegiatan'),
  ('6b1c0a00-0000-4000-8000-000000000007', 'menu.kegiatan.jenjang', '6b1c0a00-0000-4000-8000-000000000005', '/dashboard/pengaturan/jenjang',     'Network',     52, true, 'kegiatan'),
  ('6b1c0a00-0000-4000-8000-000000000008', 'menu.kegiatan.batas',   '6b1c0a00-0000-4000-8000-000000000005', '/dashboard/pengaturan/batas-beban', 'Gauge',       53, true, 'kegiatan')
ON CONFLICT (id) DO UPDATE SET label_key = EXCLUDED.label_key, parent_id = EXCLUDED.parent_id, path = EXCLUDED.path,
  icon = EXCLUDED.icon, sort_order = EXCLUDED.sort_order, is_active = EXCLUDED.is_active, modul = EXCLUDED.modul;

INSERT INTO inti.menu_permissions (menu_id, permission_id)
SELECT m.id::uuid, p.id FROM (VALUES
  ('6b1c0a00-0000-4000-8000-000000000001', 'kegiatan:buka'),
  ('6b1c0a00-0000-4000-8000-000000000002', 'kegiatan:buka'),
  ('6b1c0a00-0000-4000-8000-000000000003', 'kegiatan:ajukan'),
  ('6b1c0a00-0000-4000-8000-000000000004', 'kegiatan:pantau'),
  ('6b1c0a00-0000-4000-8000-000000000005', 'kegiatan:kelola'),
  ('6b1c0a00-0000-4000-8000-000000000006', 'kegiatan:kelola'),
  ('6b1c0a00-0000-4000-8000-000000000007', 'kegiatan:kelola'),
  ('6b1c0a00-0000-4000-8000-000000000008', 'kegiatan:kelola')
) m(id, izin)
JOIN inti.permissions p ON p.name = m.izin
ON CONFLICT DO NOTHING;
