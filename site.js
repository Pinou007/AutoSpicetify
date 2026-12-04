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
      hero_sub: "AutoSpicetify is NOT Spicetify — it is a separate open-source companion that installs Spicetify and automatically restores it after every Spotify update.",
      btn_install: "Install AutoSpicetify", btn_donate: "Donate",
      arg1_t: "Auto-Restore on Update", arg1_d: "Every time you launch Spicetify, AutoSpicetify automatically re-applies your patches so Spotify updates never break your setup.",
      arg2_t: "Clean Zero-Terminal Setup", arg2_d: "Automatically replaces Store Spotify with Desktop Spotify and installs Spicetify + Marketplace in a few clicks.",
      arg3_t: "Simple Settings App", arg3_d: "Manage startup, themes, extensions, and backups visually without typing terminal commands.",
      not_linked: "AutoSpicetify is an independent fan-made extension for Spicetify. It is NOT affiliated with Spotify AB or official Spicetify.",
      terms_btn: "Terms of Use"
    },
    fr: {
      nav_home: "Accueil", nav_docs: "Documentation", nav_dl: "Téléchargements",
      hero_sub: "AutoSpicetify n'est PAS Spicetify : c'est un utilitaire open source indépendant pour installer, mettre à jour automatiquement et gérer Spicetify.",
      btn_install: "Installer AutoSpicetify", btn_donate: "Faire un don",
      arg1_t: "Restauration automatique", arg1_d: "À chaque lancement de Spicetify, AutoSpicetify réapplique vos patchs pour éviter toute coupure après une mise à jour Spotify.",
      arg2_t: "Installation simple", arg2_d: "Remplace automatiquement Spotify Store par Spotify Desktop et installe Spicetify + Marketplace sans terminal.",
      arg3_t: "Interface de réglages", arg3_d: "Gérez démarrage, thèmes, extensions et sauvegardes en quelques clics.",
      not_linked: "AutoSpicetify est une extension indépendante pour Spicetify. Aucun lien avec Spotify AB ni Spicetify officiel.",
      terms_btn: "Conditions d'utilisation"
    },
    es: {
      nav_home: "Inicio", nav_docs: "Documentación", nav_dl: "Descargas",
      hero_sub: "AutoSpicetify NO es Spicetify: es una herramienta independiente para instalar, restaurar automáticamente y gestionar Spicetify.",
      btn_install: "Instalar AutoSpicetify", btn_donate: "Donar",
      arg1_t: "Restauración automática", arg1_d: "Reaplica Spicetify automáticamente tras cada actualización de Spotify.",
      arg2_t: "Instalación limpia", arg2_d: "Instala Spotify Desktop oficial, Spicetify y Marketplace sin usar la terminal.",
      arg3_t: "Ajustes visuales", arg3_d: "Administra temas, extensiones y copias de seguridad fácilmente.",
      not_linked: "AutoSpicetify es una extensión independiente. No está afiliado con Spotify AB ni Spicetify oficial.",
      terms_btn: "Términos de uso"
    },
    de: {
      nav_home: "Startseite", nav_docs: "Dokumentation", nav_dl: "Downloads",
      hero_sub: "AutoSpicetify ist NICHT Spicetify — es ist ein eigenständiger Begleiter zur automatischen Wiederherstellung und Verwaltung von Spicetify.",
      btn_install: "AutoSpicetify installieren", btn_donate: "Spenden",
      arg1_t: "Auto-Wiederherstellung", arg1_d: "Stellt Spicetify nach jedem Spotify-Update automatisch wieder her.",
      arg2_t: "Einfache Einrichtung", arg2_d: "Installiert Desktop-Spotify, Spicetify und Marketplace ohne Terminal.",
      arg3_t: "Übersichtliche Einstellungen", arg3_d: "Themes, Erweiterungen und Backups bequem verwalten.",
      not_linked: "AutoSpicetify ist eine unabhängige Erweiterung und steht in keiner Verbindung zu Spotify AB oder Spicetify.",
      terms_btn: "Nutzungsbedingungen"
    }
  };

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

  function applyTheme(mode) {
    const sysDark = window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches;
    const effective = mode === "system" ? (sysDark ? "dark" : "light") : mode;
    document.documentElement.setAttribute("data-theme", effective);
    const lbl = document.getElementById("theme-label");
    if (lbl) lbl.textContent = mode === "system" ? "System" : (mode === "light" ? "Light" : "Dark");
    localStorage.setItem("asp_theme", mode);
  }

  window.addEventListener("DOMContentLoaded", () => {
    const langSel = document.getElementById("footer-lang");
    if (langSel) {
      for (const [code, name] of Object.entries(LANG_NAMES)) {
        const o = document.createElement("option");
        o.value = code;
        o.textContent = name;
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

    // Download modal
    const dlModal = document.getElementById("modal-download");
    const openDl = () => dlModal && dlModal.classList.add("open");
    document.querySelectorAll(".js-open-dl").forEach((b) => b.addEventListener("click", openDl));
    if (dlModal) {
      let os = /Mac/i.test(navigator.userAgent) ? "mac" : (/Linux/i.test(navigator.userAgent) ? "linux" : "win");
      let arch = "x64";
      const updateDl = () => {
        dlModal.querySelectorAll("[data-os]").forEach((b) => b.classList.toggle("active", b.dataset.os === os));
        dlModal.querySelectorAll("[data-arch]").forEach((b) => b.classList.toggle("active", b.dataset.arch === arch));
        const btn = document.getElementById("dl-go-btn");
        const note = document.getElementById("dl-note");
        const base = "https://github.com/Pinou007/AutoSpicetify/releases/latest/download/";
        if (os === "win" && arch === "x64") {
          btn.href = base + "AutoSpicetify-Installer.exe";
          note.textContent = "Windows x64 Installer (AutoSpicetify-Installer.exe)";
        } else if (os === "win") {
          btn.href = base + "AutoSpicetify-Portable-win64.zip";
          note.textContent = "Windows " + arch.toUpperCase() + " (Portable / x64 compatible)";
        } else if (os === "mac") {
          btn.href = base + (arch === "arm64" ? "AutoSpicetify-macos-arm64.tar.gz" : "AutoSpicetify-macos-x86_64.tar.gz");
          note.textContent = "macOS " + arch.toUpperCase() + " Bundle";
        } else {
          btn.href = "docs.html";
          note.textContent = "Linux: build from source via Cargo (see Documentation).";
        }
      };
      dlModal.querySelectorAll("[data-os]").forEach((b) => b.onclick = () => { os = b.dataset.os; updateDl(); });
      dlModal.querySelectorAll("[data-arch]").forEach((b) => b.onclick = () => { arch = b.dataset.arch; updateDl(); });
      updateDl();
    }

    // Donate & Terms modals
    document.querySelectorAll("[data-modal]").forEach((trigger) => {
      trigger.addEventListener("click", () => {
        const m = document.getElementById(trigger.dataset.modal);
        if (m) m.classList.add("open");
      });
    });
    document.querySelectorAll(".modal-backdrop").forEach((bd) => {
      bd.addEventListener("click", (e) => {
        if (e.target === bd || e.target.classList.contains("modal-close")) bd.classList.remove("open");
      });
    });
  });
})();
