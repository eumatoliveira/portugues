/* Interatividade da documentação Português (.ptg) — zero dependências */

(function () {
  "use strict";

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
      showToast(label || "Copiado!");
    } catch {
      const ta = document.createElement("textarea");
      ta.value = text;
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      document.execCommand("copy");
      document.body.removeChild(ta);
      showToast(label || "Copiado!");
    }
  }

  /* 1. Abas de código (Português / English / Español / Forma interna) */
  document.querySelectorAll(".code-card").forEach((card) => {
    const tabs = card.querySelectorAll(".code-tab");
    const panels = card.querySelectorAll(".code-panel");

    tabs.forEach((tab) => {
      tab.addEventListener("click", () => {
        const target = tab.getAttribute("data-tab");
        tabs.forEach((t) => {
          const active = t === tab;
          t.classList.toggle("active", active);
          t.setAttribute("aria-selected", active ? "true" : "false");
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
          copyText(activePanel.innerText.trim(), "Código copiado!");
        }
      });
    }
  });

  /* Botão copiar do card de início rápido */
  document.querySelectorAll("[data-copy-target]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const id = btn.getAttribute("data-copy-target");
      const el = document.getElementById(id);
      if (el) {
        const clean = el.innerText.replace(/^\$\s?/gm, "").trim();
        copyText(clean, "Comandos copiados!");
      }
    });
  });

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
    modalCopy.addEventListener("click", () => copyText(modalPre.textContent, "Markdown copiado!"));
  }

  document.querySelectorAll("[data-action='copy-ai']").forEach((btn) => {
    btn.addEventListener("click", () => {
      const section = btn.closest(".doc-section");
      if (section) copyText(sectionToMarkdown(section), "Seção copiada para IA!");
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
  const indexItems = [];

  document.querySelectorAll(".doc-section[id]").forEach((sec) => {
    const title = sec.querySelector("h2")?.innerText.trim() || sec.id;
    const kicker = sec.querySelector(".section-kicker")?.innerText.trim() || "Documentação";
    const text = sec.innerText.replace(/\s+/g, " ").toLowerCase();
    indexItems.push({ id: sec.id, title, kicker, text });
  });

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
      searchResults.innerHTML = `<div class="search-result-item"><div class="search-result-title">Nenhum resultado</div><div class="search-result-sub">Tente "escreva", "treine", "PTG-0502", "painel" ou "WSL".</div></div>`;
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
})();
