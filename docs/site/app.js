/* Interatividade, i18n (PT/EN/ES) e contador de visitantes — zero dependências */

(function () {
  "use strict";

  const DICTS = window.PTG_I18N || {};
  let currentLang = "pt";
  try {
    const saved = localStorage.getItem("ptg_lang");
    if (saved && DICTS[saved]) currentLang = saved;
  } catch {}

  function t(key, fallback) {
    return (DICTS[currentLang] && DICTS[currentLang][key]) || fallback || key;
  }

  const toastEl = document.getElementById("toast");
  let toastTimer = null;

  function showToast(msg) {
    if (!toastEl) return;
    toastEl.textContent = msg;
    toastEl.classList.add("show");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => toastEl.classList.remove("show"), 2200);
  }

  async function copyText(text, label) {
    try {
      await navigator.clipboard.writeText(text);
      showToast(label || t("toast_copied", "Copiado!"));
    } catch {
      const ta = document.createElement("textarea");
      ta.value = text;
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      document.execCommand("copy");
      document.body.removeChild(ta);
      showToast(label || t("toast_copied", "Copiado!"));
    }
  }

  /* 0. Idioma PT / EN / ES + sincronização das abas de código */
  function applyLanguage(lang) {
    if (!DICTS[lang]) return;
    currentLang = lang;
    const dict = DICTS[lang];
    document.documentElement.lang = dict._langAttr || lang;
    if (dict._title) document.title = dict._title;

    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (dict[key]) el.textContent = dict[key];
    });

    document.querySelectorAll("[data-i18n-html]").forEach((el) => {
      const key = el.getAttribute("data-i18n-html");
      if (dict[key]) el.innerHTML = dict[key];
    });

    document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
      const key = el.getAttribute("data-i18n-placeholder");
      if (dict[key]) el.setAttribute("placeholder", dict[key]);
    });

    document.querySelectorAll(".lang-btn").forEach((btn) => {
      const active = btn.getAttribute("data-lang") === lang;
      btn.classList.toggle("active", active);
      btn.setAttribute("aria-pressed", active ? "true" : "false");
    });

    /* Sincroniza abas PT/EN/ES nos cards que possuem o idioma selecionado */
    document.querySelectorAll(".code-card").forEach((card) => {
      const matchingTab = card.querySelector(`.code-tab[data-tab='${lang}']`);
      if (matchingTab) matchingTab.click();
    });

    try {
      localStorage.setItem("ptg_lang", lang);
    } catch {}
    rebuildSearchIndex();
  }

  document.querySelectorAll(".lang-btn").forEach((btn) => {
    btn.addEventListener("click", () => applyLanguage(btn.getAttribute("data-lang")));
  });

  /* 1. Abas de código (Português / English / Español / Forma interna) */
  document.querySelectorAll(".code-card").forEach((card) => {
    const tabs = card.querySelectorAll(".code-tab");
    const panels = card.querySelectorAll(".code-panel");

    tabs.forEach((tab) => {
      tab.addEventListener("click", () => {
        const target = tab.getAttribute("data-tab");
        tabs.forEach((tb) => {
          const active = tb === tab;
          tb.classList.toggle("active", active);
          tb.setAttribute("aria-selected", active ? "true" : "false");
        });
        panels.forEach((p) => {
          p.classList.toggle("active", p.getAttribute("data-panel") === target);
        });
      });
    });

    const copyBtn = card.querySelector(".copy-btn");
    if (copyBtn) {
      copyBtn.addEventListener("click", () => {
        const activePanel = card.querySelector(".code-panel.active pre") || card.querySelector("pre");
        if (activePanel) {
          copyText(activePanel.innerText.trim(), t("toast_code", "Código copiado!"));
        }
      });
    }
  });

  /* Botão copiar do card de início rápido e botão copiar e-mail */
  document.querySelectorAll("[data-copy-target]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const id = btn.getAttribute("data-copy-target");
      const el = document.getElementById(id);
      if (el) {
        const clean = el.innerText.replace(/^\$\s?/gm, "").trim();
        copyText(clean, t("toast_cmds", "Comandos copiados!"));
      }
    });
  });

  const copyEmailBtn = document.getElementById("copy-email-btn");
  if (copyEmailBtn) {
    copyEmailBtn.addEventListener("click", () => {
      copyText("matheus.rob.oliveira@gmail.com", t("toast_email", "E-mail copiado!"));
    });
  }

  /* 2. Extração de Markdown da seção ("Copiar para IA" e "Ver em Markdown") */
  function sectionToMarkdown(section) {
    const title = section.querySelector("h2")?.innerText.trim() || "Português (.ptg)";
    const lines = [`# ${title}`, ""];

    section.querySelectorAll(".prose p, .prose li, .callout").forEach((node) => {
      const text = node.innerText.replace(/\s+/g, " ").trim();
      if (!text) return;
      if (node.tagName === "LI") {
        lines.push(`- ${text}`);
      } else {
        lines.push(text, "");
      }
    });

    const activeCode = section.querySelector(".code-panel.active pre") || section.querySelector(".code-panel pre");
    if (activeCode) {
      lines.push("```ptg", activeCode.innerText.trim(), "```", "");
    }

    lines.push("Fonte: https://github.com/eumatoliveira/portugues");
    return lines.join("\n").replace(/\n{3,}/g, "\n\n").trim();
  }

  const modalBackdrop = document.getElementById("md-modal");
  const modalTitle = document.getElementById("md-modal-title");
  const modalPre = document.getElementById("md-modal-pre");
  const modalCopy = document.getElementById("md-modal-copy");
  const modalCloseBtns = document.querySelectorAll("[data-close-modal]");

  function closeModal() {
    if (modalBackdrop) modalBackdrop.classList.remove("open");
  }

  modalCloseBtns.forEach((b) => b.addEventListener("click", closeModal));
  if (modalBackdrop) {
    modalBackdrop.addEventListener("click", (e) => {
      if (e.target === modalBackdrop) closeModal();
    });
  }
  if (modalCopy && modalPre) {
    modalCopy.addEventListener("click", () => copyText(modalPre.textContent, t("toast_md", "Markdown copiado!")));
  }

  document.querySelectorAll("[data-action='copy-ai']").forEach((btn) => {
    btn.addEventListener("click", () => {
      const section = btn.closest(".doc-section");
      if (section) copyText(sectionToMarkdown(section), t("toast_ai", "Seção copiada para IA!"));
    });
  });

  document.querySelectorAll("[data-action='view-md']").forEach((btn) => {
    btn.addEventListener("click", () => {
      const section = btn.closest(".doc-section");
      if (!section || !modalBackdrop || !modalPre || !modalTitle) return;
      const title = section.querySelector("h2")?.innerText.trim() || "Markdown";
      modalTitle.textContent = `Markdown — ${title}`;
      modalPre.textContent = sectionToMarkdown(section);
      modalBackdrop.classList.add("open");
    });
  });

  /* 3. Busca instantânea (atalho /) */
  const searchInput = document.getElementById("search-input");
  const searchResults = document.getElementById("search-results");
  let indexItems = [];

  function rebuildSearchIndex() {
    indexItems = [];
    document.querySelectorAll(".doc-section[id]").forEach((sec) => {
      const title = sec.querySelector("h2")?.innerText.trim() || sec.id;
      const kicker = sec.querySelector(".section-kicker")?.innerText.trim() || "Docs";
      const text = sec.innerText.replace(/\s+/g, " ").toLowerCase();
      indexItems.push({ id: sec.id, title, kicker, text });
    });
  }

  function renderSearch(query) {
    if (!searchResults) return;
    const q = query.trim().toLowerCase();
    if (!q) {
      searchResults.classList.remove("open");
      searchResults.innerHTML = "";
      return;
    }

    const matches = indexItems.filter((item) => item.title.toLowerCase().includes(q) || item.text.includes(q)).slice(0, 8);
    if (!matches.length) {
      searchResults.innerHTML = `<div class="search-result-item"><div class="search-result-title">${t("search_empty_title", "Nenhum resultado")}</div><div class="search-result-sub">${t("search_empty_sub", "")}</div></div>`;
    } else {
      searchResults.innerHTML = matches
        .map(
          (m) =>
            `<a class="search-result-item" href="#${m.id}"><div class="search-result-title">${m.title}</div><div class="search-result-sub">${m.kicker}</div></a>`
        )
        .join("");
    }
    searchResults.classList.add("open");
  }

  if (searchInput && searchResults) {
    searchInput.addEventListener("input", () => renderSearch(searchInput.value));
    searchResults.addEventListener("click", () => {
      searchResults.classList.remove("open");
      searchInput.value = "";
    });
    document.addEventListener("click", (e) => {
      if (!e.target.closest(".search-wrap")) {
        searchResults.classList.remove("open");
      }
    });
  }

  document.addEventListener("keydown", (e) => {
    if (e.key === "/" && document.activeElement !== searchInput && !e.ctrlKey && !e.metaKey && !e.altKey) {
      e.preventDefault();
      searchInput?.focus();
    } else if (e.key === "Escape") {
      searchResults?.classList.remove("open");
      closeModal();
      closeMobileMenu();
    }
  });

  /* 4. Filtro de diagnósticos PTG-XXXX */
  const filterPills = document.querySelectorAll(".filter-pill");
  const diagRows = document.querySelectorAll("#diag-table tbody tr");

  filterPills.forEach((pill) => {
    pill.addEventListener("click", () => {
      const cat = pill.getAttribute("data-cat");
      filterPills.forEach((p) => p.classList.toggle("active", p === pill));
      diagRows.forEach((row) => {
        const show = cat === "todos" || row.getAttribute("data-cat") === cat;
        row.style.display = show ? "" : "none";
      });
    });
  });

  /* 5. Menu mobile */
  const menuBtn = document.getElementById("menu-btn");
  const sidebar = document.getElementById("sidebar");
  const sidebarBackdrop = document.getElementById("sidebar-backdrop");

  function closeMobileMenu() {
    sidebar?.classList.remove("open");
    sidebarBackdrop?.classList.remove("open");
    menuBtn?.setAttribute("aria-expanded", "false");
  }

  if (menuBtn && sidebar && sidebarBackdrop) {
    menuBtn.addEventListener("click", () => {
      const isOpen = sidebar.classList.toggle("open");
      sidebarBackdrop.classList.toggle("open", isOpen);
      menuBtn.setAttribute("aria-expanded", isOpen ? "true" : "false");
    });
    sidebarBackdrop.addEventListener("click", closeMobileMenu);
    sidebar.querySelectorAll("a").forEach((a) => a.addEventListener("click", closeMobileMenu));
  }

  /* 6. Scrollspy da barra lateral */
  const sidebarLinks = Array.from(document.querySelectorAll(".sidebar-link[href^='#']"));
  const sections = sidebarLinks
    .map((l) => document.getElementById(l.getAttribute("href").slice(1)))
    .filter(Boolean);

  if ("IntersectionObserver" in window && sections.length) {
    const observer = new IntersectionObserver(
      (entries) => {
        const visible = entries
          .filter((e) => e.isIntersecting)
          .sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top);
        if (visible.length) {
          const id = visible[0].target.id;
          sidebarLinks.forEach((l) => l.classList.toggle("active", l.getAttribute("href") === `#${id}`));
        }
      },
      { rootMargin: "-80px 0px -65% 0px", threshold: 0.01 }
    );
    sections.forEach((s) => observer.observe(s));
  }

  /* 7. Contador de visitantes (counterapi.dev 1x/sessão + fallback silencioso localStorage) */
  function setVisitorDisplay(n) {
    const formatted = Number(n).toLocaleString("pt-BR");
    document.querySelectorAll("[data-visitor-count]").forEach((el) => {
      el.textContent = formatted;
    });
  }

  async function initVisitorCounter() {
    let counted = false;
    try {
      counted = sessionStorage.getItem("ptg_visit_counted") === "1";
    } catch {}

    const endpoint = counted
      ? "https://abacus.jasoncameron.dev/get/eumatoliveira-portugues/docs-visits"
      : "https://abacus.jasoncameron.dev/hit/eumatoliveira-portugues/docs-visits";

    const ctrl = typeof AbortController !== "undefined" ? new AbortController() : null;
    const timer = ctrl ? setTimeout(() => ctrl.abort(), 3000) : null;

    try {
      const res = await fetch(endpoint, { signal: ctrl ? ctrl.signal : undefined });
      if (timer) clearTimeout(timer);
      if (res.ok) {
        const data = await res.json();
        const count = typeof data.count === "number" ? data.count : Number(data.value || 1);
        if (Number.isFinite(count) && count > 0) {
          setVisitorDisplay(count);
          try {
            sessionStorage.setItem("ptg_visit_counted", "1");
            localStorage.setItem("ptg_local_visits", String(count));
          } catch {}
          return;
        }
      }
    } catch {
      if (timer) clearTimeout(timer);
    }

    /* Fallback silencioso local caso a API externa esteja bloqueada/offline */
    let localCount = 1;
    try {
      localCount = Number(localStorage.getItem("ptg_local_visits") || "0");
      if (!counted || localCount < 1) {
        localCount = Math.max(1, localCount + 1);
        localStorage.setItem("ptg_local_visits", String(localCount));
        sessionStorage.setItem("ptg_visit_counted", "1");
      }
    } catch {}
    setVisitorDisplay(localCount);
  }

  /* 8. Vídeo do hero: começa sem som; ao clicar, liga o som e reinicia */
  const heroVideo = document.getElementById("hero-video");
  if (heroVideo) {
    heroVideo.addEventListener("click", () => {
      if (heroVideo.muted) {
        heroVideo.muted = false;
        heroVideo.currentTime = 0;
        heroVideo.controls = true;
        heroVideo.loop = false;
        heroVideo.play().catch(() => {});
      }
    });
  }

  applyLanguage(currentLang);
  initVisitorCounter();
})();
