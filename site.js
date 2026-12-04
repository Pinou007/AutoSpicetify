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
      hero_sub: "AutoSpicetify is NOT Spicetify — it is an independent open-source tool that installs Spicetify and automatically restores it after every Spotify update.",
      btn_install: "Install AutoSpicetify",
      dl_title: "Download AutoSpicetify",
      arg1_t: "Auto-Restore on Update", arg1_d: "Every time you launch Spicetify, AutoSpicetify automatically re-applies your patches so Spotify updates never break your setup.",
      arg2_t: "Clean Zero-Terminal Setup", arg2_d: "Automatically replaces Store Spotify with Desktop Spotify and installs Spicetify + Marketplace in a few clicks.",
      arg3_t: "Simple Settings App", arg3_d: "Manage startup, themes, extensions, and backups visually without typing terminal commands.",
      not_linked: "AutoSpicetify is an independent extension for Spicetify. It is NOT affiliated with Spotify AB or official Spicetify.",
      terms_btn: "Terms of Use",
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
      hero_sub: "AutoSpicetify n'est PAS Spicetify : c'est un utilitaire open source indépendant pour installer, mettre à jour automatiquement et gérer Spicetify.",
      btn_install: "Installer AutoSpicetify",
      dl_title: "Télécharger AutoSpicetify",
      arg1_t: "Restauration automatique", arg1_d: "À chaque lancement de Spicetify, AutoSpicetify réapplique vos patchs pour éviter toute coupure après une mise à jour Spotify.",
      arg2_t: "Installation simple", arg2_d: "Remplace automatiquement Spotify Store par Spotify Desktop et installe Spicetify + Marketplace sans terminal.",
      arg3_t: "Interface de réglages", arg3_d: "Gérez démarrage, thèmes, extensions et sauvegardes en quelques clics.",
      not_linked: "AutoSpicetify est une extension indépendante pour Spicetify. Aucun lien avec Spotify AB ni Spicetify officiel.",
      terms_btn: "Conditions d'utilisation",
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
    },
    es: {
      nav_home: "Inicio", nav_docs: "Documentación", nav_dl: "Descargas",
      hero_sub: "AutoSpicetify NO es Spicetify: es una herramienta independiente para instalar, restaurar automáticamente y gestionar Spicetify.",
      btn_install: "Instalar AutoSpicetify",
      dl_title: "Descargar AutoSpicetify",
      arg1_t: "Restauración automática", arg1_d: "Reaplica Spicetify automáticamente tras cada actualización de Spotify.",
      arg2_t: "Instalación limpia", arg2_d: "Instala Spotify Desktop oficial, Spicetify y Marketplace sin usar la terminal.",
      arg3_t: "Ajustes visuales", arg3_d: "Administra temas, extensiones y copias de seguridad fácilmente.",
      not_linked: "AutoSpicetify es una extensión independiente. No está afiliado con Spotify AB ni Spicetify oficial.",
      terms_btn: "Términos de uso",
      thanks_title: "¡Gracias por instalar AutoSpicetify!",
      thanks_sub: "Ya puedes abrir Spicetify desde tu escritorio o menú inicio.",
      thanks_doc: "Leer documentación",
      bye_title: "¡Lamentamos que te vayas!",
      bye_sub: "AutoSpicetify ha sido desinstalado. Cuéntanos por qué te vas.",
      bye_q: "¿Por qué te vas?",
      bye_r1: "Error o fallo",
      bye_r2: "Ya no uso Spotify / Spicetify",
      bye_r3: "Falta una función",
      bye_r4: "Otro",
      bye_send: "Enviar comentario",
      bye_reinstall: "Reinstalar AutoSpicetify"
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

    // Inline Download Picker (no pop-up modal)
    const dlPanel = document.getElementById("downloads");
    if (dlPanel) {
      let os = /Mac/i.test(navigator.userAgent) ? "mac" : (/Linux/i.test(navigator.userAgent) ? "linux" : "win");
      let arch = "x64";
      const updateDl = () => {
        dlPanel.querySelectorAll("[data-os]").forEach((b) => b.classList.toggle("active", b.dataset.os === os));
        dlPanel.querySelectorAll("[data-arch]").forEach((b) => b.classList.toggle("active", b.dataset.arch === arch));
        const btn = document.getElementById("dl-go-btn");
        const note = document.getElementById("dl-note");
        const base = "https://github.com/Pinou007/AutoSpicetify/releases/latest/download/";
        if (os === "win" && arch === "x64") {
          btn.href = base + "AutoSpicetify-Installer.exe";
          note.textContent = "Windows x64 — AutoSpicetify-Installer.exe";
        } else if (os === "win") {
          btn.href = base + "AutoSpicetify-Portable-win64.zip";
          note.textContent = "Windows " + arch.toUpperCase() + " — Portable Bundle";
        } else if (os === "mac") {
          btn.href = base + (arch === "arm64" ? "AutoSpicetify-macos-arm64.tar.gz" : "AutoSpicetify-macos-x86_64.tar.gz");
          note.textContent = "macOS " + arch.toUpperCase() + " — App Bundle";
        } else {
          btn.href = "docs.html";
          note.textContent = "Linux — Build from source via Cargo (see Documentation).";
        }
      };
      dlPanel.querySelectorAll("[data-os]").forEach((b) => b.onclick = () => { os = b.dataset.os; updateDl(); });
      dlPanel.querySelectorAll("[data-arch]").forEach((b) => b.onclick = () => { arch = b.dataset.arch; updateDl(); });
      updateDl();
    }

    // Copy buttons in docs
    document.querySelectorAll(".js-copy").forEach((btn) => {
      btn.addEventListener("click", () => {
        const target = btn.closest(".cmd-wrap")?.querySelector("pre")?.textContent || "";
        navigator.clipboard?.writeText(target.trim());
        const old = btn.textContent;
        btn.textContent = "Copied";
        setTimeout(() => { btn.textContent = old; }, 1400);
      });
    });

    // Terms modal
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
