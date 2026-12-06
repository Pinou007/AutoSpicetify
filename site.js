(function() {
  const LANG_NAMES = {
    "en": "English (en-US)", "fr": "Français de France (fr-FR)", "es": "Español (es-ES)",
    "de": "Deutsch (de-DE)", "it": "Italiano (it-IT)", "pt": "Português (pt-PT)",
    "nl": "Nederlands (nl-NL)", "pl": "Polski (pl-PL)", "ro": "Română (ro-RO)",
    "cs": "Čeština (cs-CZ)", "sk": "Slovenčina (sk-SK)", "hu": "Magyar (hu-HU)",
    "sv": "Svenska (sv-SE)", "da": "Dansk (da-DK)", "nb": "Norsk (nb-NO)",
    "fi": "Suomi (fi-FI)", "el": "Ελληνικά (el-GR)", "bg": "Български (bg-BG)",
    "hr": "Hrvatski (hr-HR)", "sr": "Српски (sr-RS)", "uk": "Українська (uk-UA)",
    "ru": "Русский (ru-RU)", "lt": "Lietuvių (lt-LT)", "lv": "Latviešu (lv-LV)",
    "et": "Eesti (et-EE)", "sl": "Slovenščina (sl-SI)", "ga": "Gaeilge (ga-IE)",
    "ca": "Català (ca-ES)", "zh-CN": "简体中文 (zh-CN)", "ja": "日本語 (ja-JP)",
    "ko": "한국어 (ko-KR)", "ar": "العربية (ar-SA)", "hi": "हिन्दी (hi-IN)",
    "tr": "Türkçe (tr-TR)", "id": "Bahasa Indonesia (id-ID)", "vi": "Tiếng Việt (vi-VN)"
  };

  const T = {
    en: {
      nav_home: "Home", nav_docs: "Documentation", nav_dl: "Downloads",
      hero_sub: "AutoSpicetify is NOT Spicetify — it is an independent open-source companion that installs Spicetify and automatically restores it after every Spotify update.",
      btn_install: "Install AutoSpicetify",
      arg1_t: "Automatic Restoration", arg1_d: "Every time you launch Spicetify, AutoSpicetify re-applies your patches so Spotify updates never break your setup.",
      arg2_t: "Simple Installation", arg2_d: "Replaces Store Spotify with Desktop Spotify and installs Spicetify + Marketplace in a few clicks.",
      arg3_t: "Settings Interface", arg3_d: "Manage startup mode, themes, extensions, and backups visually without using a terminal.",
      cta_title: "Start with AutoSpicetify",
      cta_sub: "Never complain again about Spicetify uninstalling itself after a Spotify update.",
      footer_disclaimer: "AutoSpicetify is an independent extension — no link with Spotify AB or official Spicetify.",
      footer_terms: "Terms of Use",
      footer_official: "Official Spicetify",
      ext_title: "Leaving AutoSpicetify",
      ext_body: "You are about to open an external website (spicetify.app), which is not affiliated with AutoSpicetify.",
      ext_go: "Continue to spicetify.app",
      ext_cancel: "Cancel",
      thanks_title: "Thanks for installing AutoSpicetify!",
      thanks_sub: "You can now launch Spicetify from your Desktop or Start Menu. Every time Spotify updates, AutoSpicetify keeps your themes and extensions working.",
      thanks_doc: "Read Documentation",
      bye_title: "Sorry to see you go!",
      bye_sub: "AutoSpicetify has been uninstalled. Let us know why you left so we can improve.",
      bye_q: "Why are you leaving?",
      bye_r1: "Encountered a bug or error",
      bye_r2: "No longer using Spotify / Spicetify",
      bye_r3: "Missing feature",
      bye_r4: "Other",
      bye_send: "Send Feedback",
      bye_reinstall: "Reinstall AutoSpicetify"
    },
    fr: {
      nav_home: "Accueil", nav_docs: "Documentation", nav_dl: "Téléchargements",
      hero_sub: "AutoSpicetify n'est PAS Spicetify : c'est un utilitaire open source indépendant pour installer, restaurer automatiquement et gérer Spicetify.",
      btn_install: "Installer AutoSpicetify",
      arg1_t: "Restauration automatique", arg1_d: "À chaque lancement de Spicetify, AutoSpicetify réapplique vos patchs pour éviter toute coupure après une mise à jour Spotify.",
      arg2_t: "Installation simple", arg2_d: "Remplace automatiquement Spotify Store par Spotify Desktop et installe Spicetify + Marketplace sans terminal.",
      arg3_t: "Interface et réglages", arg3_d: "Gérez démarrage, thèmes, extensions et sauvegardes en quelques clics.",
      cta_title: "Commencer avec AutoSpicetify",
      cta_sub: "Ne vous plaignez plus jamais que votre Spicetify se désinstalle tout seul.",
      footer_disclaimer: "AutoSpicetify est une extension indépendante — aucun lien avec Spotify AB ni Spicetify officiel.",
      footer_terms: "Conditions d'utilisation",
      footer_official: "Spicetify Officiel",
      ext_title: "Quitter AutoSpicetify",
      ext_body: "Vous allez ouvrir un site web externe (spicetify.app), qui n'est pas lié à AutoSpicetify.",
      ext_go: "Aller sur spicetify.app",
      ext_cancel: "Annuler",
      thanks_title: "Merci d'avoir installé AutoSpicetify !",
      thanks_sub: "Vous pouvez maintenant lancer Spicetify depuis votre Bureau ou Menu Démarrer. À chaque mise à jour de Spotify, AutoSpicetify garde vos thèmes actifs.",
      thanks_doc: "Voir la documentation",
      bye_title: "Désolé de vous voir partir !",
      bye_sub: "AutoSpicetify a été désinstallé. Dites-nous pourquoi vous partez pour nous aider à l'améliorer.",
      bye_q: "Pourquoi souhaitez-vous quitter ?",
      bye_r1: "J'ai rencontré un bug ou une erreur",
      bye_r2: "Je n'utilise plus Spotify / Spicetify",
      bye_r3: "Fonctionnalité manquante",
      bye_r4: "Autre",
      bye_send: "Envoyer mon avis",
      bye_reinstall: "Réinstaller AutoSpicetify"
    }
  };

  const LOGO_SVG = `<svg width="28" height="28" viewBox="0 0 256 256" fill="none" aria-hidden="true">
    <circle cx="128" cy="128" r="120" fill="#18181B"/>
    <g class="spin-arrows">
      <path d="M40 106A92 92 0 0 1 204 66" stroke="#FF9A2E" stroke-width="14" stroke-linecap="round"/>
      <polygon points="216,86 214,46 180,70" fill="#FF8A2B"/>
      <path d="M216 150A92 92 0 0 1 52 190" stroke="#FF5E3A" stroke-width="14" stroke-linecap="round"/>
      <polygon points="40,170 42,210 76,186" fill="#FF5E3A"/>
    </g>
    <circle cx="128" cy="128" r="74" fill="#FF5E3A"/>
    <path d="M89 113C112 104 142 106 164 119" stroke="#141416" stroke-width="12.5" stroke-linecap="round"/>
    <path d="M94 133C114 126 138 128 156 138" stroke="#141416" stroke-width="10.5" stroke-linecap="round"/>
    <path d="M100 151C116 146 134 147 148 156" stroke="#141416" stroke-width="9" stroke-linecap="round"/>
  </svg>`;

  function injectSharedLayout() {
    const page = (location.pathname.split("/").pop() || "index.html").toLowerCase();
    const headerMount = document.getElementById("asp-header");
    if (headerMount) {
      headerMount.className = "site-header-wrap";
      headerMount.innerHTML = `
        <header class="site-header">
          <a class="brand" href="index.html">${LOGO_SVG}<span>AutoSpicetify</span></a>
          <nav class="nav-links">
            <a href="index.html" class="${page === "index.html" || page === "" ? "active" : ""}" data-t="nav_home">Home</a>
            <a href="docs.html" class="${page === "docs.html" ? "active" : ""}" data-t="nav_docs">Documentation</a>
            <a href="download.html" class="${page === "download.html" ? "active" : ""}" data-t="nav_dl">Downloads</a>
          </nav>
          <button type="button" class="burger-btn" id="burger-btn" aria-label="Menu">
            <svg width="20" height="20" viewBox="0 0 24 24" stroke="currentColor" fill="none" stroke-width="2.2"><line x1="3" y1="6" x2="21" y2="6"/><line x1="3" y1="12" x2="21" y2="12"/><line x1="3" y1="18" x2="21" y2="18"/></svg>
          </button>
        </header>
        <div class="mobile-drawer" id="mobile-drawer">
          <a href="index.html" class="${page === "index.html" || page === "" ? "active" : ""}" data-t="nav_home">Home</a>
          <a href="docs.html" class="${page === "docs.html" ? "active" : ""}" data-t="nav_docs">Documentation</a>
          <a href="download.html" class="${page === "download.html" ? "active" : ""}" data-t="nav_dl">Downloads</a>
        </div>
      `;
    }

    const footerMount = document.getElementById("asp-footer");
    if (footerMount) {
      footerMount.className = "site-footer-wrap";
      footerMount.innerHTML = `
        <footer class="site-footer">
          <div class="footer-left">
            <div class="footer-brand">${LOGO_SVG}<span>AutoSpicetify &bull; Pinou007</span></div>
            <span data-t="footer_disclaimer"></span>
          </div>
          <div class="footer-links">
            <a href="https://github.com/Pinou007/AutoSpicetify" target="_blank" rel="noopener noreferrer">GitHub</a>
            <button type="button" id="btn-official-spice" data-t="footer_official">Official Spicetify</button>
            <a href="terms.html" data-t="footer_terms">Terms of Use</a>
          </div>
          <div class="footer-controls">
            <button type="button" class="footer-ctrl-btn theme-icon-btn" id="theme-toggle" aria-label="Theme"></button>
            <select id="footer-lang" class="footer-ctrl-btn" aria-label="Language"></select>
          </div>
        </footer>
        <div class="modal-backdrop" id="modal-ext">
          <div class="modal">
            <div class="modal-head">
              <h3 data-t="ext_title">Leaving AutoSpicetify</h3>
              <button type="button" class="modal-close" aria-label="Close">&times;</button>
            </div>
            <p style="font-size:13.5px;color:var(--muted);" data-t="ext_body"></p>
            <div style="display:flex;justify-content:flex-end;gap:10px;">
              <button type="button" class="btn btn-outline btn-sm modal-close" data-t="ext_cancel">Cancel</button>
              <a class="btn btn-primary btn-sm" href="https://spicetify.app" target="_blank" rel="noopener noreferrer" data-t="ext_go">Continue</a>
            </div>
          </div>
        </div>
      `;
    }
  }

  function detectLang() {
    const stored = localStorage.getItem("asp_lang");
    if (stored && LANG_NAMES[stored]) return stored;
    const nav = (navigator.language || "en").toLowerCase();
    if (nav.startsWith("zh")) return "zh-CN";
    const short = nav.split("-")[0];
    return LANG_NAMES[short] ? short : "en";
  }

  function applyLang(code) {
    const dict = Object.assign({}, T.en, T[code] || {});
    document.documentElement.lang = code;
    document.documentElement.dir = code === "ar" ? "rtl" : "ltr";
    document.querySelectorAll("[data-t]").forEach((el) => {
      const k = el.getAttribute("data-t");
      if (dict[k]) el.textContent = dict[k];
    });
    const sel = document.getElementById("footer-lang");
    if (sel) sel.value = code;
    localStorage.setItem("asp_lang", code);
  }

  const THEME_ICONS = {
    system: '<svg viewBox="0 0 24 24"><rect x="2" y="3" width="20" height="14" rx="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/></svg>',
    dark: '<svg viewBox="0 0 24 24"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>',
    light: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="5"/><line x1="12" y1="1" x2="12" y2="3"/><line x1="12" y1="21" x2="12" y2="23"/><line x1="4.22" y1="4.22" x2="5.64" y2="5.64"/><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"/><line x1="1" y1="12" x2="3" y2="12"/><line x1="21" y1="12" x2="23" y2="12"/><line x1="4.22" y1="19.78" x2="5.64" y2="18.36"/><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"/></svg>'
  };

  function applyTheme(mode) {
    const sysDark = window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches;
    const effective = mode === "system" ? (sysDark ? "dark" : "light") : mode;
    document.documentElement.setAttribute("data-theme", effective);
    const tBtn = document.getElementById("theme-toggle");
    if (tBtn) {
      tBtn.innerHTML = THEME_ICONS[mode] || THEME_ICONS.system;
      tBtn.title = "Theme: " + mode;
    }
    localStorage.setItem("asp_theme", mode);
  }

  window.addEventListener("DOMContentLoaded", () => {
    injectSharedLayout();

    const burger = document.getElementById("burger-btn");
    const drawer = document.getElementById("mobile-drawer");
    if (burger && drawer) {
      burger.onclick = () => drawer.classList.toggle("open");
    }

    const langSel = document.getElementById("footer-lang");
    if (langSel) {
      for (const [code, name] of Object.entries(LANG_NAMES)) {
        const o = document.createElement("option");
        o.value = code; o.textContent = name;
        langSel.appendChild(o);
      }
      langSel.onchange = () => applyLang(langSel.value);
    }
    applyLang(detectLang());

    let themeMode = localStorage.getItem("asp_theme") || "system";
    applyTheme(themeMode);
    const tBtn = document.getElementById("theme-toggle");
    if (tBtn) {
      tBtn.onclick = () => {
        themeMode = themeMode === "system" ? "dark" : (themeMode === "dark" ? "light" : "system");
        applyTheme(themeMode);
      };
    }

    const extModal = document.getElementById("modal-ext");
    const offBtn = document.getElementById("btn-official-spice");
    if (offBtn && extModal) {
      offBtn.onclick = () => extModal.classList.add("open");
    }
    document.querySelectorAll(".js-ext-spice").forEach((el) => {
      el.addEventListener("click", (e) => {
        e.preventDefault();
        if (extModal) extModal.classList.add("open");
      });
    });

    document.querySelectorAll(".modal-backdrop").forEach((bd) => {
      bd.addEventListener("click", (e) => {
        if (e.target === bd || e.target.classList.contains("modal-close")) bd.classList.remove("open");
      });
    });

    document.querySelectorAll(".js-copy").forEach((btn) => {
      btn.addEventListener("click", () => {
        const target = btn.closest(".cmd-wrap")?.querySelector("pre")?.textContent || "";
        navigator.clipboard?.writeText(target.trim());
        const old = btn.textContent;
        btn.textContent = "Copied";
        setTimeout(() => { btn.textContent = old; }, 1400);
      });
    });
  });
})();
