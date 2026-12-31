/*
 * Kernel: small Markdown converter (e.g. for the README in the info window).
 *
 * Supports exactly what our texts need: headings, paragraphs, quotes, lists, tables,
 * code blocks, **bold**, *italic*, `code`, [links](…). All text is escaped first – so
 * embedded HTML is never executed but shown as text.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  function escapeHtml(text) {
    return text
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  /** Formatting within a line. */
  function inline(text) {
    let s = escapeHtml(text);

    // "Park" code first so that nothing inside it is converted.
    const codes = [];
    s = s.replace(/`([^`]+)`/g, (m, code) => {
      codes.push(code);
      return `\u0000${codes.length - 1}\u0000`;
    });

    s = s.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
    s = s.replace(/(^|[^*\w])\*([^*\s][^*]*)\*/g, '$1<em>$2</em>');
    // Make bare web addresses clickable – BEFORE the [text](link) references, so that addresses
    // in references are not converted twice.
    s = s.replace(/(^|[\s>])(https?:\/\/[^\s<)]+)/g, (m, pre, url) => `${pre}<a href="${url}" data-link>${url}</a>`);
    s = s.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (m, label, href) => `<a href="${href}" data-link>${label}</a>`);

    s = s.replace(/\u0000(\d+)\u0000/g, (m, i) => `<code>${codes[Number(i)]}</code>`);
    return s;
  }

  const RE = {
    heading: /^(#{1,6})\s+(.*)$/,
    fence: /^```/,
    quote: /^\s*>\s?/,
    ul: /^\s*[-*]\s+/,
    ol: /^\s*\d+\.\s+/,
    hr: /^\s*(-{3,}|\*{3,})\s*$/,
    tableSep: /^\s*\|?\s*:?-{3,}:?\s*(\|\s*:?-{3,}:?\s*)*\|?\s*$/,
  };

  function cells(line) {
    return line.trim().replace(/^\|/, '').replace(/\|$/, '').split('|').map((c) => c.trim());
  }

  function startsBlock(line) {
    return RE.heading.test(line) || RE.fence.test(line) || RE.quote.test(line) ||
      RE.ul.test(line) || RE.ol.test(line) || RE.hr.test(line);
  }

  /** Converts Markdown text to HTML. */
  function render(markdown) {
    const lines = String(markdown).replace(/\r\n?/g, '\n').split('\n');
    const out = [];
    let i = 0;

    while (i < lines.length) {
      const line = lines[i];
      let m;

      if (!line.trim()) { i++; continue; }
      // Images (e.g. screenshots) are only shown on the project page.
      if (/^\s*!\[[^\]]*\]\([^)]*\)\s*$/.test(line)) { i++; continue; }

      if (RE.fence.test(line)) {
        const buf = [];
        i++;
        while (i < lines.length && !RE.fence.test(lines[i])) buf.push(lines[i++]);
        i++;
        out.push(`<pre><code>${escapeHtml(buf.join('\n'))}</code></pre>`);
        continue;
      }

      if ((m = line.match(RE.heading))) {
        const level = m[1].length;
        out.push(`<h${level}>${inline(m[2])}</h${level}>`);
        i++;
        continue;
      }

      if (RE.hr.test(line)) { out.push('<hr>'); i++; continue; }

      if (line.includes('|') && i + 1 < lines.length && RE.tableSep.test(lines[i + 1])) {
        const head = cells(line);
        i += 2;
        const rows = [];
        while (i < lines.length && lines[i].includes('|') && lines[i].trim()) rows.push(cells(lines[i++]));
        out.push(
          '<table><thead><tr>' + head.map((c) => `<th>${inline(c)}</th>`).join('') + '</tr></thead><tbody>' +
          rows.map((r) => '<tr>' + r.map((c) => `<td>${inline(c)}</td>`).join('') + '</tr>').join('') +
          '</tbody></table>'
        );
        continue;
      }

      if (RE.quote.test(line)) {
        const buf = [];
        while (i < lines.length && RE.quote.test(lines[i])) buf.push(lines[i++].replace(RE.quote, ''));
        out.push(`<blockquote>${render(buf.join('\n'))}</blockquote>`);
        continue;
      }

      if (RE.ul.test(line) || RE.ol.test(line)) {
        const ordered = RE.ol.test(line);
        const re = ordered ? RE.ol : RE.ul;
        const items = [];
        while (i < lines.length && re.test(lines[i])) {
          let item = lines[i++].replace(re, '');
          // indented continuation lines belong to the list item
          while (i < lines.length && /^\s{2,}\S/.test(lines[i]) && !RE.ul.test(lines[i]) && !RE.ol.test(lines[i])) {
            item += ' ' + lines[i++].trim();
          }
          items.push(`<li>${inline(item)}</li>`);
        }
        const tag = ordered ? 'ol' : 'ul';
        out.push(`<${tag}>${items.join('')}</${tag}>`);
        continue;
      }

      const buf = [];
      while (i < lines.length && lines[i].trim() && !startsBlock(lines[i])) buf.push(lines[i++].trim());
      out.push(`<p>${inline(buf.join(' '))}</p>`);
    }

    return out.join('\n');
  }

  Pegel.markdown = Object.freeze({ render, escapeHtml });
})(window.Pegel);
