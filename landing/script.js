(() => {
  'use strict';

  // 1. 3-state color-scheme toggle (Auto / Dark / Light) synced with <meta name="color-scheme">
  const metaScheme = document.querySelector('meta[name="color-scheme"]');
  const themeBtn = document.getElementById('theme-toggle');
  const themeIcon = document.getElementById('theme-icon');
  const themeLabel = document.getElementById('theme-label');
  const THEME_KEY = 'ferrislicer-theme';
  const states = ['auto', 'dark', 'light'];

  function applyTheme(state) {
    if (state === 'dark' || state === 'light') {
      metaScheme.setAttribute('content', state);
      localStorage.setItem(THEME_KEY, state);
    } else {
      metaScheme.setAttribute('content', 'light dark');
      localStorage.removeItem(THEME_KEY);
    }
    const labels = { auto: ['◐', 'Auto'], dark: ['☾', 'Oscuro'], light: ['☀', 'Claro'] };
    const [icon, text] = labels[state] || labels.auto;
    if (themeIcon) themeIcon.textContent = icon;
    if (themeLabel) themeLabel.textContent = text;
  }

  let currentTheme = localStorage.getItem(THEME_KEY) || 'auto';
  if (!states.includes(currentTheme)) currentTheme = 'auto';
  applyTheme(currentTheme);

  if (themeBtn) {
    themeBtn.addEventListener('click', () => {
      currentTheme = states[(states.indexOf(currentTheme) + 1) % states.length];
      applyTheme(currentTheme);
    });
  }

  // 2. Hero interactive screenshot tabs + Lightbox (<dialog>)
  const shots = [
    {
      src: 'assets/shot-start.png',
      title: 'Pantalla de inicio',
      caption: 'Pantalla de inicio limpia con historial reciente y 6 modelos de calibración renderizados en 3D en vivo.'
    },
    {
      src: 'assets/shot-prepare.png',
      title: 'Prepare + Reglas + Auto-Orient',
      caption: 'Vista Prepare con reglas milimétricas laterales, cartel frontal de impresora, Auto-Orient y auditoría de malla.'
    },
    {
      src: 'assets/shot-preview.png',
      title: 'Preview 3D + Soportes Árbol',
      caption: 'Vista Preview con soportes árbol orgánicos, oclusión Z-buffer real, deslizador de capas e inspector de G-code.'
    },
    {
      src: 'assets/shot-light.png',
      title: 'Tema Claro CAD',
      caption: 'Tema Claro de ingeniería CAD con alto contraste y barra de ventana unificada.'
    }
  ];

  const heroImg = document.getElementById('hero-shot-img');
  const heroCaption = document.getElementById('hero-shot-caption');
  const heroZoomBtn = document.getElementById('hero-zoom-btn');
  let activeHeroShotIndex = 2;

  document.querySelectorAll('.tab-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      document.querySelectorAll('.tab-btn').forEach((b) => {
        b.classList.remove('active');
        b.setAttribute('aria-selected', 'false');
      });
      btn.classList.add('active');
      btn.setAttribute('aria-selected', 'true');
      const src = btn.dataset.shot;
      const cap = btn.dataset.caption;
      if (heroImg && src) heroImg.src = src;
      if (heroCaption && cap) heroCaption.textContent = cap;
      const idx = shots.findIndex((s) => s.src === src);
      if (idx >= 0) activeHeroShotIndex = idx;
    });
  });

  const lightbox = document.getElementById('lightbox');
  const lbImg = document.getElementById('lightbox-img');
  const lbTitle = document.getElementById('lightbox-title');
  const lbCaption = document.getElementById('lightbox-caption');
  let lbIndex = 0;

  function openLightbox(index) {
    lbIndex = (index + shots.length) % shots.length;
    const item = shots[lbIndex];
    if (lbImg) {
      lbImg.src = item.src;
      lbImg.alt = item.title;
    }
    if (lbTitle) lbTitle.textContent = `FerriSlicer — ${item.title}`;
    if (lbCaption) lbCaption.textContent = item.caption;
    if (lightbox && !lightbox.open) lightbox.showModal();
  }

  if (heroZoomBtn) {
    heroZoomBtn.addEventListener('click', () => openLightbox(activeHeroShotIndex));
  }
  document.querySelectorAll('[data-lightbox-index]').forEach((btn) => {
    btn.addEventListener('click', () => openLightbox(Number(btn.dataset.lightboxIndex)));
  });

  document.getElementById('lb-prev')?.addEventListener('click', () => openLightbox(lbIndex - 1));
  document.getElementById('lb-next')?.addEventListener('click', () => openLightbox(lbIndex + 1));
  document.getElementById('lb-close')?.addEventListener('click', () => lightbox?.close());

  lightbox?.addEventListener('click', (e) => {
    if (e.target === lightbox) lightbox.close();
  });

  document.addEventListener('keydown', (e) => {
    if (!lightbox?.open) return;
    if (e.key === 'ArrowLeft') openLightbox(lbIndex - 1);
    if (e.key === 'ArrowRight') openLightbox(lbIndex + 1);
  });

  // 3. Interactive Printer & Filament Explorer
  const samplePrinters = [
    { name: 'Bambu Lab X1-Carbon', meta: '256×256×256 • CoreXY • Bambu' },
    { name: 'Bambu Lab P1S', meta: '256×256×256 • CoreXY • Bambu' },
    { name: 'Bambu Lab A1 Mini', meta: '180×180×180 • Bed Slinger • Bambu' },
    { name: 'Bambu Lab H2D', meta: '350×320×325 • CoreXY • Bambu' },
    { name: 'Prusa CORE One', meta: '250×220×270 • CoreXY • Marlin' },
    { name: 'Prusa MK4S', meta: '250×210×220 • Bed Slinger • Marlin' },
    { name: 'Voron 2.4 R2 350', meta: '350×350×330 • CoreXY • Klipper' },
    { name: 'Voron Trident 300', meta: '300×300×250 • CoreXY • Klipper' },
    { name: 'Creality K2 Plus', meta: '350×350×350 • CoreXY • Klipper' },
    { name: 'Creality K1C', meta: '220×220×250 • CoreXY • Klipper' },
    { name: 'Elegoo Centauri Carbon', meta: '256×256×256 • CoreXY • Klipper' },
    { name: 'QIDI Plus4', meta: '305×305×280 • CoreXY • Klipper' },
    { name: 'Anycubic Kobra S1', meta: '250×250×250 • CoreXY • Klipper' },
    { name: 'Sovol SV08', meta: '350×350×345 • CoreXY • Klipper' },
    { name: 'Flsun S1', meta: '320×320×430 • Delta • Klipper' },
    { name: 'RatRig V-Core 4 400', meta: '400×400×400 • CoreXY • Klipper' }
  ];

  const sampleFilaments = [
    { name: 'Bambu PLA Basic', meta: 'PLA • 220°C / 55°C • 21 mm³/s', color: '#38bdf8' },
    { name: 'Bambu PETG HF', meta: 'PETG • 240°C / 70°C • 21 mm³/s', color: '#10b981' },
    { name: 'Bambu PAHT-CF', meta: 'PA-CF • 290°C / 100°C • 11 mm³/s', color: '#475569' },
    { name: 'Bambu PPS-CF', meta: 'PPS-CF • 325°C / 115°C • 8 mm³/s', color: '#334155' },
    { name: 'Polymaker PolyTerra PLA', meta: 'PLA • 210°C / 55°C • 16 mm³/s', color: '#34d399' },
    { name: 'Polymaker PolyLite ASA', meta: 'ASA • 260°C / 100°C • 17 mm³/s', color: '#f43f5e' },
    { name: 'Polymaker PA12-CF', meta: 'PA-CF • 280°C / 90°C • 11 mm³/s', color: '#64748b' },
    { name: 'Prusament PETG', meta: 'PETG • 245°C / 80°C • 13 mm³/s', color: '#ea580c' },
    { name: 'eSUN PLA+ High Speed', meta: 'PLA • 220°C / 60°C • 24 mm³/s', color: '#60a5fa' },
    { name: 'eSUN ABS+', meta: 'ABS • 255°C / 100°C • 16 mm³/s', color: '#f59e0b' },
    { name: 'Sunlu Rapid PETG', meta: 'PETG • 240°C / 75°C • 18 mm³/s', color: '#2dd4bf' },
    { name: 'NinjaTek NinjaFlex 85A', meta: 'TPU • 230°C / 45°C • 2.5 mm³/s', color: '#c084fc' },
    { name: 'Sakata 3D PLA 850', meta: 'PLA • 210°C / 60°C • 19 mm³/s', color: '#38bdf8' },
    { name: 'Smartfil EP (PETG)', meta: 'PETG • 240°C / 75°C • 14 mm³/s', color: '#10b981' },
    { name: 'Creality Hyper PLA', meta: 'PLA • 220°C / 55°C • 25 mm³/s', color: '#3b82f6' },
    { name: 'Generic TPU 95A', meta: 'TPU • 225°C / 45°C • 3.6 mm³/s', color: '#a855f7' }
  ];

  let activeDb = 'printers';
  const dbGrid = document.getElementById('db-results');
  const dbSearch = document.getElementById('db-search');

  function renderDb() {
    if (!dbGrid) return;
    const q = (dbSearch?.value || '').trim().toLowerCase();
    const list = activeDb === 'printers' ? samplePrinters : sampleFilaments;
    const filtered = list.filter((item) =>
      `${item.name} ${item.meta}`.toLowerCase().includes(q)
    );
    dbGrid.textContent = '';
    if (filtered.length === 0) {
      const empty = document.createElement('p');
      empty.textContent = 'Sin coincidencias en la muestra. FerriSlicer incluye 114 impresoras y 155 materiales completos.';
      empty.style.color = 'var(--text-soft)';
      dbGrid.appendChild(empty);
      return;
    }
    filtered.forEach((item) => {
      const card = document.createElement('div');
      card.className = 'db-item';
      const title = document.createElement('div');
      title.className = 'db-item-title';
      if (item.color) {
        const dot = document.createElement('span');
        dot.className = 'swatch';
        dot.style.background = item.color;
        title.appendChild(dot);
      }
      const nameSpan = document.createElement('span');
      nameSpan.textContent = item.name;
      title.appendChild(nameSpan);

      const meta = document.createElement('div');
      meta.className = 'db-item-meta';
      meta.textContent = item.meta;

      card.append(title, meta);
      dbGrid.appendChild(card);
    });
  }

  document.querySelectorAll('.seg-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      document.querySelectorAll('.seg-btn').forEach((b) => {
        b.classList.remove('active');
        b.setAttribute('aria-selected', 'false');
      });
      btn.classList.add('active');
      btn.setAttribute('aria-selected', 'true');
      activeDb = btn.dataset.db;
      renderDb();
    });
  });

  dbSearch?.addEventListener('input', renderDb);
  renderDb();

  // 4. Copy CLI command buttons
  document.querySelectorAll('.copy-btn').forEach((btn) => {
    btn.addEventListener('click', async () => {
      const text = btn.dataset.copy || '';
      try {
        await navigator.clipboard.writeText(text);
        const orig = btn.textContent;
        btn.textContent = 'Copiado ✓';
        setTimeout(() => {
          btn.textContent = orig;
        }, 1600);
      } catch {
        btn.textContent = 'Selecciona';
      }
    });
  });

  // 5. Scroll reveal animations
  const revealEls = document.querySelectorAll('.reveal');
  if ('IntersectionObserver' in window && !window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    const observer = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add('is-visible');
            observer.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.12 }
    );
    revealEls.forEach((el) => observer.observe(el));
  } else {
    revealEls.forEach((el) => el.classList.add('is-visible'));
  }
})();
