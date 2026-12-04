(() => {
  const ctx = window.__AGY_CHAT_CTX__;
  if (!ctx || typeof ctx !== 'object') return;

  const STYLE_ID = 'agy-chat-theme-style';
  const BG_ID = 'agy-chat-live-bg';
  const FONT_STYLE_ID = 'agy-chat-font-style';
  const DOCK_ID = 'agy-chat-dock';

  const appName = String(ctx.app || '').toLowerCase();
  const cfg = ctx.config || {};
  const themes = ctx.themes || {};
  const mediaBase = String(ctx.mediaBase || '').replace(/\/+$/, '');
  const mediaList = Array.isArray(ctx.mediaList) ? ctx.mediaList : [];

  const enabledForApp =
    appName === 'discord'
      ? cfg.discordThemeEnabled !== false
      : appName === 'zalo'
        ? cfg.zaloThemeEnabled !== false
        : false;

  function cleanupInjected() {
    const st = document.getElementById(STYLE_ID);
    if (st) st.remove();
    const fs = document.getElementById(FONT_STYLE_ID);
    if (fs) fs.remove();
    const dock = document.getElementById(DOCK_ID);
    if (dock) dock.remove();
    const bg = document.getElementById(BG_ID);
    if (bg) {
      const v = bg.querySelector('video');
      if (v) {
        try {
          v.pause();
          v.removeAttribute('src');
          v.load();
        } catch (_) {}
      }
      bg.remove();
    }
    if (window.__AGY_CHAT_OBSERVER__) {
      try {
        window.__AGY_CHAT_OBSERVER__.disconnect();
      } catch (_) {}
      window.__AGY_CHAT_OBSERVER__ = null;
    }
  }

  const isDiscordOverlay =
    appName === 'discord' &&
    (/\/(?:popout|overlay)(?:\/|\?|$)/i.test(String(location.pathname || '')) ||
      /discord overlay/i.test(String(document.title || '')));

  if (!enabledForApp || isDiscordOverlay) {
    cleanupInjected();
    return;
  }

  const theme = themes[cfg.themeName] || themes['Gemini-chan Live'] || Object.values(themes)[0] || {
    primary: '#c084fc',
    secondary: '#f472b6',
    borderColor: 'rgba(192, 132, 252, 0.34)',
    overlayRgb: '10, 8, 20',
    sidebarBg: 'rgba(10, 8, 20, 0.34)',
    aiCardBg: 'rgba(12, 10, 24, 0.68)',
    inputGlassBg: 'rgba(12, 10, 24, 0.58)',
    btnBg: 'rgba(28, 20, 46, 0.58)',
    modalBg: 'rgba(11, 9, 22, 0.94)',
    cardSelectedBg: 'rgba(38, 24, 62, 0.68)',
    textColor: '#f8fafc',
  };

  function resolveMediaUrl(rel) {
    const raw = String(rel || '').trim();
    if (!raw) return '';
    if (/^(https?:|data:|blob:)/i.test(raw)) return raw;
    const norm = raw.replace(/\\/g, '/').replace(/^\/+/, '');
    if (norm.startsWith('assets/') || norm.startsWith('downloads_video/') || norm.startsWith('user_media/')) {
      return `${mediaBase}/${norm.split('/').map(encodeURIComponent).join('/')}`;
    }
    return '';
  }

  const wpEnabled = cfg.wpEnabled !== false;
  const wpMode = cfg.wpMode === 'image' ? 'image' : 'video';
  const liveVideo = appName === 'discord'
    ? (cfg.discordLiveVideo !== undefined ? cfg.discordLiveVideo === true : cfg.chatLiveVideo !== false)
    : appName === 'zalo'
      ? (cfg.zaloLiveVideo !== undefined ? cfg.zaloLiveVideo === true : cfg.chatLiveVideo !== false)
      : (cfg.chatLiveVideo !== false);
  const rawVideo = cfg.customVideo || theme.wallpaperVideo || '';
  const rawImage = cfg.customWp || theme.wallpaper || '';
  const appCustomBg =
    appName === 'discord'
      ? String(cfg.discordCustomBg || '').trim()
      : appName === 'zalo'
        ? String(cfg.zaloCustomBg || '').trim()
        : '';

  let mediaUrl = '';
  let mediaIsVideo = false;
  if (wpEnabled) {
    if (appCustomBg) {
      mediaUrl = resolveMediaUrl(appCustomBg);
      mediaIsVideo = /\.(mp4|webm|mov|m4v)(\?|$)/i.test(mediaUrl);
    } else if (wpMode === 'video' && rawVideo) {
      mediaUrl = resolveMediaUrl(rawVideo);
      mediaIsVideo = /\.(mp4|webm|mov|m4v)(\?|$)/i.test(mediaUrl);
    } else if (rawImage) {
      mediaUrl = resolveMediaUrl(rawImage);
      mediaIsVideo = /\.(mp4|webm|mov|m4v)(\?|$)/i.test(mediaUrl);
    } else if (rawVideo) {
      mediaUrl = resolveMediaUrl(rawVideo);
      mediaIsVideo = /\.(mp4|webm|mov|m4v)(\?|$)/i.test(mediaUrl);
    }
  }

  const rawAppDim =
    appName === 'discord'
      ? cfg.discordDimming
      : appName === 'zalo'
        ? cfg.zaloDimming
        : cfg.dimming;
  const dimPct = Number.isFinite(Number(rawAppDim))
    ? Math.max(0, Math.min(85, Number(rawAppDim)))
    : 24;
  const dimAlpha = (dimPct / 100).toFixed(2);
  const rawAppGlass =
    appName === 'discord'
      ? cfg.discordGlassOpacity
      : appName === 'zalo'
        ? cfg.zaloGlassOpacity
        : 36;
  const glassPct = Number.isFinite(Number(rawAppGlass))
    ? Math.max(10, Math.min(90, Number(rawAppGlass)))
    : 36;
  const g = glassPct / 100;
  const rawAppBright =
    appName === 'discord'
      ? cfg.discordBgBrightness
      : appName === 'zalo'
        ? cfg.zaloBgBrightness
        : 108;
  const bgBright = Number.isFinite(Number(rawAppBright))
    ? Math.max(60, Math.min(150, Number(rawAppBright)))
    : 108;
  const blurPx = Number.isFinite(Number(cfg.glassBlur)) ? Math.max(0, Math.min(20, Number(cfg.glassBlur))) : 4;
  const chatTextColor = /^#[0-9a-f]{3,8}$/i.test(String(cfg.chatTextColor || '').trim())
    ? String(cfg.chatTextColor).trim()
    : '#ffffff';
  const chatSubColor = '#e2e8f0';
  const chatMutedColor = '#cbd5e1';
  const bubblePct = Number.isFinite(Number(cfg.chatBubbleOpacity))
    ? Math.max(20, Math.min(92, Number(cfg.chatBubbleOpacity)))
    : 58;
  const overlayRgb = theme.overlayRgb || '10, 8, 20';
  const T = overlayRgb;
  const A = (v) => Math.max(0, Math.min(0.92, v)).toFixed(2);
  const paneA = A(g);
  const listA = A(Math.max(0.08, g - 0.08));
  const headA = A(g + 0.06);
  const inputA = A(g + 0.16);
  const quoteA = A(g + 0.28);
  const bubbleAlpha = (bubblePct / 100).toFixed(2);
  const bubbleMeAlpha = Math.min(0.92, bubblePct / 100 + 0.08).toFixed(2);
  const laneAlpha = A(Math.max(0, g - 0.22));
  const primary = theme.primary || '#c084fc';
  const secondary = theme.secondary || '#f472b6';
  const borderColor = theme.borderColor || 'rgba(192, 132, 252, 0.30)';
  const sidebarBg = theme.sidebarBg || `rgba(${overlayRgb}, 0.34)`;
  const panelBg = theme.aiCardBg || `rgba(${overlayRgb}, 0.56)`;
  const inputBg = theme.inputGlassBg || `rgba(${overlayRgb}, 0.54)`;
  const modalBg = theme.modalBg || `rgba(${overlayRgb}, 0.94)`;
  const selectedBg = theme.cardSelectedBg || `rgba(${overlayRgb}, 0.68)`;

  async function ensureFontCss() {
    let fs = document.getElementById(FONT_STYLE_ID);
    if (!cfg.cuteFontEnabled || !cfg.cuteFont || cfg.cuteFont === 'Default') {
      if (fs) fs.remove();
      return '';
    }
    if (!window.__AGY_MALI_LOADED__ && mediaBase) {
      window.__AGY_MALI_LOADED__ = true;
      for (const file of ['mali-500-vi.woff2', 'mali-500-latin.woff2']) {
        try {
          const resp = await fetch(`${mediaBase}/assets/fonts/${file}`);
          if (resp.ok) {
            const buf = await resp.arrayBuffer();
            const ff = new FontFace('Mali', buf, { style: 'normal', weight: '500' });
            await ff.load();
            document.fonts.add(ff);
          }
        } catch (_) {}
      }
    }
    const chosen = String(cfg.cuteFont).replace(/['"]/g, '');
    return `'${chosen}', 'Mali', 'Quicksand', 'Segoe UI', sans-serif`;
  }

  async function fetchBlobUrl(url) {
    if (!url || /^(data:|blob:)/i.test(url)) return url;
    const cache = (window.__AGY_CHAT_BLOB_CACHE__ = window.__AGY_CHAT_BLOB_CACHE__ || {});
    if (cache[url]) return cache[url];
    try {
      const resp = await fetch(url);
      if (!resp.ok) return url;
      const blob = await resp.blob();
      const bUrl = URL.createObjectURL(blob);
      // Revoke stale entries so RAM stays lean when user swaps wallpapers
      for (const [k, oldUrl] of Object.entries(cache)) {
        if (k !== url) {
          try { URL.revokeObjectURL(oldUrl); } catch (_) {}
          delete cache[k];
        }
      }
      cache[url] = bUrl;
      return bUrl;
    } catch (_) {
      return url;
    }
  }

  async function resolvePlayableSrc(url) {
    if (!url || /^(data:|blob:)/i.test(url)) return url;
    if (appName === 'discord') return fetchBlobUrl(url);
    return url;
  }

  async function makePosterUrl(srcUrl) {
    if (!srcUrl) return null;
    const posterCache = (window.__AGY_CHAT_POSTER_CACHE__ = window.__AGY_CHAT_POSTER_CACHE__ || {});
    if (posterCache[srcUrl]) return posterCache[srcUrl];

    const captureFrame = (videoSrc) => new Promise((resolve) => {
      let done = false;
      const vid = document.createElement('video');
      vid.muted = true;
      vid.playsInline = true;
      vid.preload = 'auto';
      if (/^http:/i.test(videoSrc)) vid.crossOrigin = 'anonymous';

      const finish = (res) => {
        if (done) return;
        done = true;
        clearTimeout(timer);
        try {
          vid.pause();
          vid.removeAttribute('src');
          vid.load();
        } catch (_) {}
        resolve(res);
      };

      const timer = setTimeout(() => finish(null), 8000);

      vid.addEventListener('error', () => finish(null), { once: true });
      vid.addEventListener('loadeddata', () => {
        try {
          const targetT = Math.min(1, ((Number.isFinite(vid.duration) && vid.duration > 0) ? vid.duration : 2) * 0.1);
          vid.currentTime = targetT;
        } catch (_) {
          finish(null);
        }
      }, { once: true });
      vid.addEventListener('seeked', () => {
        try {
          const vw = vid.videoWidth || 1920;
          const vh = vid.videoHeight || 1080;
          const dpr = window.devicePixelRatio || 1;
          const viewW = Math.max(window.innerWidth || 0, (window.screen && window.screen.width) || 0);
          const viewH = Math.max(window.innerHeight || 0, (window.screen && window.screen.height) || 0);
          const rawW = Math.max(1, Math.round(viewW * dpr));
          const rawH = Math.max(1, Math.round(viewH * dpr));
          const scale = Math.min(1, 1920 / rawW);
          const targetW = Math.max(640, Math.round(rawW * scale));
          const targetH = Math.max(360, Math.round(rawH * scale));
          const canvas = document.createElement('canvas');
          canvas.width = targetW;
          canvas.height = targetH;
          const c2d = canvas.getContext('2d');
          if (!c2d) return finish(null);
          const ratio = Math.max(targetW / vw, targetH / vh);
          const drawW = vw * ratio;
          const drawH = vh * ratio;
          c2d.drawImage(vid, (targetW - drawW) / 2, (targetH - drawH) / 2, drawW, drawH);
          canvas.toBlob((blob) => {
            if (!blob) return finish(null);
            finish(URL.createObjectURL(blob));
          }, 'image/jpeg', 0.88);
        } catch (_) {
          finish(null);
        }
      }, { once: true });

      vid.src = videoSrc;
    });

    const firstSrc = appName === 'discord' ? await fetchBlobUrl(srcUrl) : srcUrl;
    let poster = await captureFrame(firstSrc);
    if (!poster && firstSrc === srcUrl) {
      const blobSrc = await fetchBlobUrl(srcUrl);
      if (blobSrc && blobSrc !== srcUrl) {
        poster = await captureFrame(blobSrc);
      }
    }

    const blobCache = window.__AGY_CHAT_BLOB_CACHE__;
    if (blobCache && blobCache[srcUrl]) {
      try { URL.revokeObjectURL(blobCache[srcUrl]); } catch (_) {}
      delete blobCache[srcUrl];
    }

    if (poster) {
      for (const [k, oldPoster] of Object.entries(posterCache)) {
        if (k !== srcUrl) {
          try { URL.revokeObjectURL(oldPoster); } catch (_) {}
          delete posterCache[k];
        }
      }
      posterCache[srcUrl] = poster;
    }
    return poster;
  }

  async function ensureBackdropDom() {
    if (!document.body) return;
    let bg = document.getElementById(BG_ID);
    if (!bg) {
      bg = document.createElement('div');
      bg.id = BG_ID;
      document.body.prepend(bg);
    }
    bg.style.cssText = [
      'position: fixed',
      'inset: 0',
      'z-index: 0',
      'pointer-events: none',
      'overflow: hidden',
      `background: ${theme.pureBg || `linear-gradient(155deg, rgba(${overlayRgb}, 0.96), #070912)`}`,
    ].join(';');

    const prevKey = bg.dataset.mediaKey || '';
    const mediaMode = mediaIsVideo ? (liveVideo ? 'v' : 'p') : 'i';
    const nextKey = `${mediaMode}:${mediaUrl}`;
    if (prevKey !== nextKey) {
      bg.dataset.mediaKey = nextKey;
      const oldVid = bg.querySelector('video');
      if (oldVid) {
        try {
          oldVid.pause();
          oldVid.removeAttribute('src');
          oldVid.load();
        } catch (_) {}
      }
      bg.innerHTML = '';

      if (mediaUrl) {
        let renderAsImage = !mediaIsVideo;
        let playable = '';
        if (mediaIsVideo && !liveVideo) {
          const poster = await makePosterUrl(mediaUrl);
          if (bg.dataset.mediaKey !== nextKey) return;
          if (poster) {
            playable = poster;
            renderAsImage = true;
          }
        }
        if (!playable) {
          playable = await resolvePlayableSrc(mediaUrl);
          if (bg.dataset.mediaKey !== nextKey) return;
        }
        if (!renderAsImage) {
          const vid = document.createElement('video');
          vid.src = playable;
          vid.autoplay = true;
          vid.loop = true;
          vid.muted = true;
          vid.playsInline = true;
          vid.style.cssText = 'position:absolute;inset:0;width:100%;height:100%;object-fit:cover;transform:translateZ(0) scale(1.01);will-change:transform;';
          vid.addEventListener('canplay', () => {
            if (!document.hidden && vid.paused) vid.play().catch(() => {});
          });
          vid.addEventListener('error', async () => {
            if (vid.dataset.blobFallback === '1') return;
            vid.dataset.blobFallback = '1';
            const bUrl = await fetchBlobUrl(mediaUrl);
            if (bUrl && bUrl !== vid.src) {
              vid.src = bUrl;
              vid.play().catch(() => {});
            }
          });
          vid.play().catch(() => {});
          bg.appendChild(vid);
        } else {
          const img = document.createElement('img');
          img.src = playable;
          img.style.cssText = 'position:absolute;inset:0;width:100%;height:100%;object-fit:cover;';
          bg.appendChild(img);
        }
      }

      const dimmer = document.createElement('div');
      dimmer.id = 'agy-chat-dimmer';
      bg.appendChild(dimmer);
    }

    const dimmer = bg.querySelector('#agy-chat-dimmer');
    if (dimmer) {
      dimmer.style.cssText = [
        'position: absolute',
        'inset: 0',
        `background: radial-gradient(circle at 50% 35%, rgba(${T}, ${(dimPct * 0.65 / 100).toFixed(2)}) 0%, rgba(${T}, ${dimAlpha}) 100%)`,
        'pointer-events: none',
      ].join(';');
    }
    const mediaEl = bg.querySelector('video, img');
    if (mediaEl) {
      mediaEl.style.filter = `brightness(${(bgBright / 100).toFixed(2)}) saturate(1.06)`;
    }
  }

  ensureFontCss();
  const fontStack = cfg.cuteFontEnabled && cfg.cuteFont && cfg.cuteFont !== 'Default'
    ? `'${String(cfg.cuteFont).replace(/['"]/g, '')}', 'Mali', 'Quicksand', 'Segoe UI', sans-serif`
    : '';
  const fontRule = fontStack
    ? `body, button, input, textarea, [class*="markup_"], [class*="messageContent_"], .text, .msg-item { font-family: ${fontStack} !important; }`
    : '';

  const discordCss = `
    html, body, #app-mount {
      background: transparent !important;
      background-color: transparent !important;
    }
    html, body, #app-mount, #app-mount [class*="theme-"],
    .custom-theme-background, [class*="theme-dark"], [class*="theme-darker"] {
      --custom-theme-background: none !important;
      --background-gradient: none !important;
      --background-gradient-lowest: none !important;
      --background-primary: rgba(${T}, ${listA}) !important;
      --background-secondary: rgba(${T}, ${paneA}) !important;
      --background-secondary-alt: rgba(${T}, ${headA}) !important;
      --background-tertiary: rgba(${T}, ${headA}) !important;
      --background-base-low: rgba(${T}, ${listA}) !important;
      --background-base-lower: rgba(${T}, ${paneA}) !important;
      --background-base-lowest: rgba(${T}, ${headA}) !important;
      --bg-base-primary: rgba(${T}, ${listA}) !important;
      --bg-base-secondary: rgba(${T}, ${paneA}) !important;
      --bg-base-tertiary: rgba(${T}, ${headA}) !important;
      --bg-overlay-chat: rgba(${T}, ${laneAlpha}) !important;
      --background-surface-high: rgba(${T}, ${paneA}) !important;
      --background-surface-higher: rgba(${T}, ${inputA}) !important;
      --background-surface-highest: rgba(${T}, ${inputA}) !important;
      --chat-background-default: transparent !important;
      --home-background: transparent !important;
      --channeltextarea-background: rgba(${T}, ${inputA}) !important;
      --card-primary-bg: ${panelBg} !important;
      --card-background-default: ${panelBg} !important;
      --card-secondary-bg: rgba(255, 255, 255, 0.06) !important;
      --card-primary-pressed-bg: ${selectedBg} !important;
      --card-secondary-pressed-bg: ${selectedBg} !important;
      --background-floating: ${modalBg} !important;
      --background-modifier-selected: ${selectedBg} !important;
      --background-modifier-hover: rgba(255, 255, 255, 0.10) !important;
      --brand-500: ${primary} !important;
      --text-normal: ${chatTextColor} !important;
      --text-default: ${chatTextColor} !important;
      --header-primary: #ffffff !important;
      --header-secondary: ${chatSubColor} !important;
      --text-muted: ${chatMutedColor} !important;
      --channels-default: ${chatSubColor} !important;
      --interactive-normal: ${chatSubColor} !important;
      --interactive-hover: #ffffff !important;
      --interactive-active: #ffffff !important;
      --channel-icon: ${chatSubColor} !important;
      --text-link: #7dd3fc !important;
      --scrollbar-thin-thumb: ${borderColor} !important;
      --scrollbar-auto-thumb: ${borderColor} !important;
    }
    #app-mount {
      position: relative !important;
      z-index: 1 !important;
    }
    [class*="app_"], [class*="bg_"], [class*="layers_"], [class*="layer_"],
    [class*="container_"], [class*="base_"], [class*="content_"],
    [class*="chat_"], [class*="chatContent_"], [class*="noChannel_"],
    [class*="page_"], [class*="tabBody_"], [class*="peopleColumn_"],
    [class*="privateChannels_"], [class*="scroller_"] {
      background: transparent !important;
      background-color: transparent !important;
      background-image: none !important;
    }
    [class*="wrapper_"][class*="guilds_"], nav[class*="guilds_"] {
      background: rgba(${T}, ${headA}) !important;
      background-image: none !important;
      border-right: 1px solid ${borderColor} !important;
    }
    [class*="sidebar_"], [class*="sidebarList_"], [class*="panels_"],
    [class*="members_"], [class*="membersWrap_"], [class*="nowPlayingColumn_"] {
      background: rgba(${T}, ${paneA}) !important;
      background-image: none !important;
      border-color: ${borderColor} !important;
    }
    [class*="container_"][class*="themed_"] {
      background-image: none !important;
    }
    [class*="chat_"] > section[class*="title_"], [class*="title_"][class*="container_"] {
      background: rgba(${T}, ${headA}) !important;
      border-bottom: 1px solid ${borderColor} !important;
    }
    [class*="messagesWrapper_"], [class*="peopleList_"] {
      background: rgba(${T}, ${laneAlpha}) !important;
    }
    [class*="messageListItem_"] > [class*="message_"],
    [class*="message_"][class*="cozy_"] {
      background: rgba(${T}, ${bubbleAlpha}) !important;
      border: 1px solid rgba(255, 255, 255, 0.08) !important;
      border-radius: 10px !important;
      margin: 4px 12px 4px 10px !important;
      padding-top: 6px !important;
      padding-bottom: 6px !important;
    }
    [class*="message_"]:hover {
      background: rgba(${T}, ${bubbleMeAlpha}) !important;
    }
    [class*="message_"], [class*="contents_"],
    [class*="markup_"], [class*="messageContent_"],
    [class*="repliedTextPreview_"], [class*="embedDescription_"] {
      color: ${chatTextColor} !important;
      text-shadow: 0 1px 2px rgba(0, 0, 0, 0.85) !important;
    }
    [class*="timestamp_"], [class*="edited_"], [class*="subtext_"],
    [class*="activityText_"] {
      color: ${chatMutedColor} !important;
      text-shadow: 0 1px 2px rgba(0, 0, 0, 0.80) !important;
    }
    [class*="name_"], [class*="channelName_"], [class*="username_"],
    [class*="title_"], [class*="headerText_"], [class*="peopleListItem_"] {
      text-shadow: 0 1px 2px rgba(0, 0, 0, 0.85) !important;
    }
    [class*="itemCard_"] {
      background: rgba(${T}, ${bubbleAlpha}) !important;
      border: 1px solid ${borderColor} !important;
    }
    [class*="channelTextArea_"] [class*="scrollableContainer_"],
    form[class*="form_"] [class*="channelTextArea_"] {
      background: rgba(${T}, ${inputA}) !important;
      border: 1px solid ${borderColor} !important;
      border-radius: 14px !important;
      box-shadow: 0 4px 20px rgba(0, 0, 0, 0.35) !important;
      color: ${chatTextColor} !important;
    }
    [class*="menu_"], [class*="popout_"], [class*="root_"][role="dialog"],
    [class*="modal_"], [class*="userPopoutOuter_"] {
      background: ${modalBg} !important;
      border: 1px solid ${borderColor} !important;
    }
    ::selection { background: ${primary} !important; color: #0b0f19 !important; }
    ${fontRule}
  `;

  const zaloCss = `
    html, body, :root, :root .dark, :root .light {
      background: transparent !important;
      --bg-default: transparent !important;
      --surface-background: rgba(${T}, ${listA}) !important;
      --surface-background-subtle: rgba(${T}, ${paneA}) !important;
      --surface-alt: rgba(${T}, ${bubbleAlpha}) !important;
      --surface-background-overlay: ${modalBg} !important;
      --layer-background: rgba(${T}, ${listA}) !important;
      --layer-background-subtle: rgba(${T}, ${paneA}) !important;
      --layer-background-hover: rgba(255, 255, 255, 0.10) !important;
      --layer-background-selected: ${selectedBg} !important;
      --layer-background-CSC: rgba(${T}, ${laneAlpha}) !important;
      --layer-background-pinned: rgba(${T}, ${headA}) !important;
      --layer-background-leftmenu: rgba(${T}, ${headA}) !important;
      --layer-background-leftmenu-hover: rgba(255, 255, 255, 0.14) !important;
      --layer-background-leftmenu-selected: ${selectedBg} !important;
      --layer-background-navbar-normal: rgba(${T}, ${headA}) !important;
      --layer-background-navbar-hover: rgba(255, 255, 255, 0.14) !important;
      --layer-background-navbar-selected: ${selectedBg} !important;
      --text-primary: ${chatTextColor} !important;
      --text-secondary: ${chatSubColor} !important;
      --text-secondary5: ${chatSubColor} !important;
      --text-placeholder: ${chatMutedColor} !important;
      --text-information: #7dd3fc !important;
      --text-mention: ${secondary} !important;
      --icon-primary: #f8fafc !important;
      --icon-secondary: ${chatSubColor} !important;
      --border: ${borderColor} !important;
      --border-subtle: ${borderColor} !important;
      --divider: rgba(255, 255, 255, 0.12) !important;
      --divider-subtle: rgba(255, 255, 255, 0.08) !important;
      --floating-menu: ${modalBg} !important;
      --reaction-background: rgba(${T}, ${bubbleAlpha}) !important;
      --bg-message-info: rgba(${T}, ${inputA}) !important;
      --input-grey: rgba(${T}, ${inputA}) !important;
      --input-white: rgba(${T}, ${inputA}) !important;
      --input-field-bg-filled: rgba(${T}, ${inputA}) !important;
      --input-field-bg-filled-hover: rgba(${T}, ${quoteA}) !important;
      --N0: rgba(${T}, ${paneA}) !important;
      --N5: rgba(${T}, ${paneA}) !important;
      --N10: rgba(${T}, ${headA}) !important;
      --N15: rgba(${T}, ${quoteA}) !important;
      --N20: rgba(${T}, ${headA}) !important;
      --N25: rgba(${T}, ${inputA}) !important;
      --N30: rgba(${T}, ${quoteA}) !important;
      --N40: rgba(148, 163, 184, 0.35) !important;
      --N50: ${chatMutedColor} !important;
      --N60: ${chatMutedColor} !important;
      --N70: ${chatSubColor} !important;
      --N80: ${chatSubColor} !important;
      --N90: ${chatTextColor} !important;
      --N100: ${chatTextColor} !important;
      --N200: ${chatTextColor} !important;
      --N300: ${chatTextColor} !important;
      --N350: #ffffff !important;
      --NG10: rgba(${T}, ${inputA}) !important;
      --NG15: rgba(${T}, ${inputA}) !important;
      --NG20: rgba(${T}, ${quoteA}) !important;
      --NG50: ${chatMutedColor} !important;
      --NG60: ${chatMutedColor} !important;
      --NG70: ${chatSubColor} !important;
      --NG80: ${chatTextColor} !important;
      --NG90: #ffffff !important;
      --NG100: #ffffff !important;
      --white: rgba(${T}, ${paneA}) !important;
      --white-message: rgba(${T}, ${bubbleAlpha}) !important;
      --white-message-selected: rgba(${T}, ${bubbleMeAlpha}) !important;
      --white-quote: rgba(${T}, ${quoteA}) !important;
      --white-quote-selected: rgba(${T}, ${A(g + 0.36)}) !important;
      --white-trans: rgba(${T}, ${listA}) !important;
      --white300: rgba(${T}, ${inputA}) !important;
      --background: transparent !important;
      --layer-background-subtile: rgba(${T}, ${paneA}) !important;
    }
    #app, #app-page, #container, #chatOnboard, .chat-onboard {
      background: transparent !important;
      background-color: transparent !important;
    }
    #app, #app-page, #container {
      position: relative !important;
      z-index: 1 !important;
    }
    #titleBar, .titlebar {
      background: rgba(${T}, ${headA}) !important;
      border-bottom: 1px solid ${borderColor} !important;
      color: #ffffff !important;
    }
    #sidebarNav {
      background: rgba(${T}, ${headA}) !important;
      border-right: 1px solid ${borderColor} !important;
    }
    #conversationList, #conversationListId, .conv-list-compact, .conv-list-semi-compact {
      background: rgba(${T}, ${listA}) !important;
      border-right: 1px solid ${borderColor} !important;
    }
    #chatView, .message-view, .chat-content, .chat-view-body, #messageView {
      background: rgba(${T}, ${laneAlpha}) !important;
    }
    .chat-header, #header, .header-chat {
      background: rgba(${T}, ${headA}) !important;
      border-bottom: 1px solid ${borderColor} !important;
    }
    .chat-box-bar, .chat-input-container, #chatInput {
      background: rgba(${T}, ${inputA}) !important;
      border-top: 1px solid ${borderColor} !important;
      color: ${chatTextColor} !important;
    }
    .card, .card--text, .bubble-message, .msg-item .card {
      background: rgba(${T}, ${bubbleAlpha}) !important;
      border: 1px solid rgba(255, 255, 255, 0.14) !important;
      color: ${chatTextColor} !important;
    }
    .card.me, .card--text.me, .bubble-message.me, .msg-item .card.me {
      background: rgba(${T}, ${bubbleMeAlpha}) !important;
      border: 1px solid ${borderColor} !important;
      color: ${chatTextColor} !important;
    }
    .message-quote-fragment__container,
    .message-quote-fragment__container--white,
    [class*="message-quote-fragment"],
    [class*="quote-banner"],
    .card--quote,
    .reply-message,
    .composer-quote,
    .link-preview-v2,
    .chat-input-link-preview,
    .file-item {
      background: rgba(${T}, ${quoteA}) !important;
      background-color: rgba(${T}, ${quoteA}) !important;
      border: 1px solid ${borderColor} !important;
      color: ${chatTextColor} !important;
    }
    [class*="message-quote-fragment"] *,
    [class*="quote-banner"] *,
    .card--quote *,
    .reply-message *,
    .link-preview-v2 * {
      color: ${chatTextColor} !important;
      text-shadow: 0 1px 2px rgba(0, 0, 0, 0.85) !important;
    }
    [class*="message-quote-fragment"] [class*="content"],
    [class*="message-quote-fragment"] [class*="desc"],
    .link-preview-v2 [class*="desc"] {
      color: ${chatSubColor} !important;
    }
    .card .text, .card--text .text, .bubble-message .text, .msg-item .text,
    .conv-item-title, .conv-item-body, .header-title, #richInput, .rich-input,
    .chat-onboard, .chat-onboard span, .chat-onboard div {
      color: ${chatTextColor} !important;
      text-shadow: 0 1px 2px rgba(0, 0, 0, 0.85) !important;
    }
    .card-send-time, .msg-item .time, .conv-item-time, .truncate-2 {
      color: ${chatMutedColor} !important;
      text-shadow: 0 1px 2px rgba(0, 0, 0, 0.80) !important;
    }
    .card a, .bubble-message a, .text-is-link {
      color: #7dd3fc !important;
    }
    .zmenu, .popover-v2, .zl-modal__dialog, .context-menu {
      background: ${modalBg} !important;
      border: 1px solid ${borderColor} !important;
      color: ${chatTextColor} !important;
    }
    ${fontRule}
  `;

  const dockCss = `
    #${DOCK_ID} {
      position: fixed;
      right: 16px;
      bottom: 76px;
      z-index: 2147483000;
      font-family: 'Quicksand', 'Segoe UI', sans-serif;
      display: flex;
      flex-direction: column;
      align-items: flex-end;
      gap: 8px;
      pointer-events: none;
    }
    #${DOCK_ID} * { box-sizing: border-box; text-shadow: none !important; }
    #agy-chat-toggle {
      pointer-events: auto;
      height: 34px;
      padding: 0 12px;
      border-radius: 999px;
      border: 1px solid ${borderColor};
      background: rgba(12, 14, 26, 0.88);
      color: #f8fafc;
      font-size: 12px;
      font-weight: 700;
      cursor: pointer;
      display: flex;
      align-items: center;
      gap: 6px;
      box-shadow: 0 6px 20px rgba(0, 0, 0, 0.45);
      opacity: 0.78;
      transition: opacity 0.15s ease, transform 0.15s ease;
    }
    #agy-chat-toggle:hover { opacity: 1; transform: translateY(-1px); border-color: ${primary}; }
    #agy-chat-panel {
      pointer-events: auto;
      width: 330px;
      max-height: 72vh;
      background: rgba(11, 13, 24, 0.96);
      border: 1px solid ${borderColor};
      border-radius: 14px;
      box-shadow: 0 18px 48px rgba(0, 0, 0, 0.65);
      color: #f8fafc;
      display: none;
      flex-direction: column;
      overflow: hidden;
    }
    #agy-chat-panel.open { display: flex; }
    .agy-dp-hd {
      padding: 10px 12px;
      border-bottom: 1px solid rgba(255, 255, 255, 0.10);
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 8px;
      font-size: 13px;
      font-weight: 700;
    }
    .agy-dp-body {
      padding: 10px 12px;
      display: flex;
      flex-direction: column;
      gap: 9px;
      overflow-y: auto;
      font-size: 12px;
    }
    .agy-dp-row {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 8px;
    }
    .agy-dp-btn {
      padding: 5px 10px;
      border-radius: 7px;
      border: 1px solid rgba(255, 255, 255, 0.16);
      background: rgba(255, 255, 255, 0.08);
      color: #f8fafc;
      font-size: 11.5px;
      font-weight: 600;
      cursor: pointer;
    }
    .agy-dp-btn:hover { border-color: ${primary}; background: rgba(168, 85, 247, 0.25); }
    .agy-dp-btn.active { border-color: ${primary}; background: rgba(168, 85, 247, 0.35); color: #fff; }
    .agy-dp-sel {
      background: rgba(5, 7, 15, 0.9);
      border: 1px solid rgba(255, 255, 255, 0.16);
      color: #f8fafc;
      border-radius: 7px;
      padding: 4px 8px;
      font-size: 11.5px;
      outline: none;
    }
    .agy-dp-list {
      display: flex;
      flex-direction: column;
      gap: 5px;
      max-height: 220px;
      overflow-y: auto;
      padding-right: 2px;
    }
    .agy-dp-item {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 8px;
      padding: 6px 8px;
      border-radius: 8px;
      border: 1px solid rgba(255, 255, 255, 0.10);
      background: rgba(255, 255, 255, 0.04);
      cursor: pointer;
      font-size: 11.5px;
      color: #e2e8f0;
      text-align: left;
    }
    .agy-dp-item:hover { border-color: ${primary}; background: rgba(255, 255, 255, 0.09); }
    .agy-dp-item.active { border-color: ${primary}; background: rgba(168, 85, 247, 0.24); color: #fff; font-weight: 700; }
    .agy-dp-tag {
      font-size: 10px;
      padding: 1px 6px;
      border-radius: 999px;
      background: rgba(56, 189, 248, 0.18);
      color: #bae6fd;
      flex-shrink: 0;
    }
    .agy-dp-tag.vid { background: rgba(168, 85, 247, 0.26); color: #e9d5ff; }
  `;

  function ensureStyleEl() {
    const host = document.head || document.documentElement;
    if (!host) return false;
    let st = document.getElementById(STYLE_ID);
    if (!st) {
      st = document.createElement('style');
      st.id = STYLE_ID;
      host.appendChild(st);
    }
    st.textContent = (appName === 'discord' ? discordCss : zaloCss) + '\n' + dockCss;
    return true;
  }

  function saveChatPatch(patch) {
    try {
      const latestCtx = window.__AGY_CHAT_CTX__ || {};
      latestCtx.config = Object.assign({}, latestCtx.config || {}, patch);
      window.__AGY_CHAT_CTX__ = latestCtx;
      if (typeof window.agySaveThemeConfig === 'function') {
        window.agySaveThemeConfig(JSON.stringify(patch));
      }
    } catch (_) {}
  }

  function el(tag, attrs, text) {
    const node = document.createElement(tag);
    if (attrs) {
      for (const [k, v] of Object.entries(attrs)) {
        if (k === 'class') node.className = v;
        else if (k === 'style') node.style.cssText = v;
        else node.setAttribute(k, v);
      }
    }
    if (text !== undefined) node.textContent = text;
    return node;
  }

  function ensureDockDom() {
    if (!document.body || (appName !== 'discord' && appName !== 'zalo')) return;
    const isDiscord = appName === 'discord';
    const DOCK_VER = '2';
    const bgKey = isDiscord ? 'discordCustomBg' : 'zaloCustomBg';
    const liveKey = isDiscord ? 'discordLiveVideo' : 'zaloLiveVideo';
    const dimKey = isDiscord ? 'discordDimming' : 'zaloDimming';
    const brightKey = isDiscord ? 'discordBgBrightness' : 'zaloBgBrightness';
    const glassKey = isDiscord ? 'discordGlassOpacity' : 'zaloGlassOpacity';
    const appTitle = isDiscord ? 'Discord' : 'Zalo';

    let dock = document.getElementById(DOCK_ID);
    if (dock && dock.dataset.ver !== DOCK_VER) {
      dock.remove();
      dock = null;
    }
    if (!dock) {
      dock = el('div', { id: DOCK_ID });
      dock.dataset.ver = DOCK_VER;
      const panel = el('div', { id: 'agy-chat-panel' });
      const toggle = el('button', { id: 'agy-chat-toggle', type: 'button', title: `Đổi nền riêng cho ${appTitle}` }, `✦ Nền ${appTitle}`);
      toggle.addEventListener('click', () => {
        panel.classList.toggle('open');
      });

      const hd = el('div', { class: 'agy-dp-hd' });
      const hdTitle = el('span', null, `Nền riêng · ${appTitle}`);
      const hdActions = el('div', { style: 'display:flex;gap:6px;align-items:center;' });
      const btnSync = el('button', { class: 'agy-dp-btn', id: 'agy-dp-sync', type: 'button', title: 'Theo Antigravity' }, 'Theo app chính');
      btnSync.addEventListener('click', () => saveChatPatch({ [bgKey]: '' }));
      const btnClose = el('button', { class: 'agy-dp-btn', type: 'button' }, '×');
      btnClose.addEventListener('click', () => panel.classList.remove('open'));
      hdActions.appendChild(btnSync);
      hdActions.appendChild(btnClose);
      hd.appendChild(hdTitle);
      hd.appendChild(hdActions);
      panel.appendChild(hd);

      const body = el('div', { class: 'agy-dp-body' });

      // Presets
      const rPre = el('div', { style: 'display:flex;gap:5px;' });
      for (const [pLbl, pPatch] of [
        ['Sáng trong', { [dimKey]: 18, [brightKey]: 115, [glassKey]: 28, chatBubbleOpacity: 50 }],
        ['Cân bằng', { [dimKey]: 28, [brightKey]: 105, [glassKey]: 40, chatBubbleOpacity: 62 }],
        ['Tối dễ đọc', { [dimKey]: 52, [brightKey]: 92, [glassKey]: 64, chatBubbleOpacity: 78 }],
      ]) {
        const pb = el('button', { class: 'agy-dp-btn', type: 'button', style: 'flex:1;' }, pLbl);
        pb.addEventListener('click', () => saveChatPatch(pPatch));
        rPre.appendChild(pb);
      }
      body.appendChild(rPre);

      // Row 1: Live Video toggle
      const rLive = el('label', { class: 'agy-dp-row', style: 'cursor:pointer;' });
      rLive.appendChild(el('span', null, 'Nền động (Video)'));
      const chkLive = el('input', { type: 'checkbox', id: 'agy-dp-live' });
      chkLive.addEventListener('change', () => saveChatPatch({ [liveKey]: chkLive.checked }));
      rLive.appendChild(chkLive);
      body.appendChild(rLive);

      // Row 2: Text Color
      const rText = el('div', { class: 'agy-dp-row' });
      rText.appendChild(el('span', null, 'Màu chữ chat'));
      const selText = el('select', { class: 'agy-dp-sel', id: 'agy-dp-text' });
      for (const [val, lbl] of [
        ['#ffffff', 'Trắng nét (#FFF)'],
        ['#fef3c7', 'Kem ấm (#FEF3C7)'],
        ['#e0f2fe', 'Xanh sáng (#E0F2FE)'],
        ['#fce7f3', 'Hồng sáng (#FCE7F3)'],
      ]) {
        const opt = el('option', { value: val }, lbl);
        selText.appendChild(opt);
      }
      selText.addEventListener('change', () => saveChatPatch({ chatTextColor: selText.value }));
      rText.appendChild(selText);
      body.appendChild(rText);

      const addSliderRow = (label, id, valId, min, max, curVal, key) => {
        const wrap = el('div', { style: 'display:flex;flex-direction:column;gap:3px;' });
        const lbl = el('div', { class: 'agy-dp-row' });
        lbl.appendChild(el('span', null, label));
        const valEl = el('span', { id: valId }, `${curVal}%`);
        lbl.appendChild(valEl);
        const rng = el('input', { type: 'range', id, min: String(min), max: String(max), style: 'width:100%;' });
        rng.addEventListener('input', () => { valEl.textContent = `${rng.value}%`; });
        rng.addEventListener('change', () => saveChatPatch({ [key]: parseInt(rng.value, 10) }));
        wrap.appendChild(lbl);
        wrap.appendChild(rng);
        body.appendChild(wrap);
      };

      addSliderRow('Độ sáng ảnh nền', 'agy-dp-bright', 'agy-dp-bright-val', 60, 150, bgBright, brightKey);
      addSliderRow(`Lớp phủ tối ${appTitle}`, 'agy-dp-dim', 'agy-dp-dim-val', 0, 85, dimPct, dimKey);
      addSliderRow('Độ đục khung UI', 'agy-dp-glass', 'agy-dp-glass-val', 10, 90, glassPct, glassKey);
      addSliderRow('Độ đậm tin nhắn', 'agy-dp-bub', 'agy-dp-bub-val', 20, 92, bubblePct, 'chatBubbleOpacity');

      // Row 5: Pick local file + filter tabs
      const rTools = el('div', { class: 'agy-dp-row', style: 'gap:6px;' });
      const fileInp = el('input', { type: 'file', id: 'agy-dp-file', accept: 'video/*,image/*', style: 'display:none;' });
      const btnUpload = el('button', { class: 'agy-dp-btn', type: 'button', style: 'flex:1;' }, '+ Chọn ảnh / video từ máy');
      btnUpload.addEventListener('click', () => fileInp.click());
      fileInp.addEventListener('change', async () => {
        const f = fileInp.files && fileInp.files[0];
        if (!f || !mediaBase) return;
        btnUpload.textContent = 'Đang tải...';
        try {
          const resp = await fetch(`${mediaBase}/upload?name=${encodeURIComponent(f.name)}`, {
            method: 'POST',
            body: f,
          });
          if (resp.ok) {
            const data = await resp.json();
            if (data && data.url) {
              const patch = { [bgKey]: data.url };
              if (data.kind === 'video') patch[liveKey] = true;
              saveChatPatch(patch);
            }
          }
        } catch (_) {}
        btnUpload.textContent = '+ Chọn ảnh / video từ máy';
        fileInp.value = '';
      });
      rTools.appendChild(fileInp);
      rTools.appendChild(btnUpload);
      body.appendChild(rTools);

      const rTabs = el('div', { style: 'display:flex;gap:5px;' });
      for (const [fKey, fLbl] of [['all', 'Tất cả'], ['video', 'Video động'], ['image', 'Ảnh tĩnh']]) {
        const tb = el('button', { class: 'agy-dp-btn', type: 'button', 'data-filter': fKey, style: 'flex:1;' }, fLbl);
        tb.addEventListener('click', () => {
          dock.dataset.filter = fKey;
          syncDockState();
        });
        rTabs.appendChild(tb);
      }
      body.appendChild(rTabs);

      const listEl = el('div', { class: 'agy-dp-list', id: 'agy-dp-list' });
      body.appendChild(listEl);

      panel.appendChild(body);
      dock.appendChild(panel);
      dock.appendChild(toggle);
      dock.dataset.filter = 'all';
      document.body.appendChild(dock);
    }

    function syncDockState() {
      const latest = (window.__AGY_CHAT_CTX__ && window.__AGY_CHAT_CTX__.config) || cfg;
      const activeList = (window.__AGY_CHAT_CTX__ && Array.isArray(window.__AGY_CHAT_CTX__.mediaList))
        ? window.__AGY_CHAT_CTX__.mediaList
        : mediaList;
      const curCustom = String(latest[bgKey] || '');
      const curLive = latest[liveKey] !== undefined ? latest[liveKey] === true : latest.chatLiveVideo !== false;
      const curDim = Number.isFinite(Number(latest[dimKey])) ? Number(latest[dimKey]) : dimPct;
      const curBright = Number.isFinite(Number(latest[brightKey])) ? Number(latest[brightKey]) : bgBright;
      const curGlass = Number.isFinite(Number(latest[glassKey])) ? Number(latest[glassKey]) : glassPct;
      const curBub = Number.isFinite(Number(latest.chatBubbleOpacity)) ? Number(latest.chatBubbleOpacity) : bubblePct;
      const curText = String(latest.chatTextColor || '#ffffff');
      const fMode = dock.dataset.filter || 'all';

      const chkLive = document.getElementById('agy-dp-live');
      if (chkLive) chkLive.checked = curLive;
      const selText = document.getElementById('agy-dp-text');
      if (selText) selText.value = curText;
      for (const [sId, vId, val] of [
        ['agy-dp-bright', 'agy-dp-bright-val', curBright],
        ['agy-dp-dim', 'agy-dp-dim-val', curDim],
        ['agy-dp-glass', 'agy-dp-glass-val', curGlass],
        ['agy-dp-bub', 'agy-dp-bub-val', curBub],
      ]) {
        const sEl = document.getElementById(sId);
        const vEl = document.getElementById(vId);
        if (sEl) sEl.value = String(val);
        if (vEl) vEl.textContent = `${val}%`;
      }
      const btnSync = document.getElementById('agy-dp-sync');
      if (btnSync) btnSync.classList.toggle('active', !curCustom);

      dock.querySelectorAll('[data-filter]').forEach((b) => {
        b.classList.toggle('active', b.getAttribute('data-filter') === fMode);
      });

      const listEl = document.getElementById('agy-dp-list');
      if (!listEl) return;
      listEl.textContent = '';
      const filtered = activeList.filter((it) => fMode === 'all' || it.kind === fMode);
      for (const item of filtered) {
        const isAct = curCustom === item.url;
        const btn = el('button', { class: `agy-dp-item${isAct ? ' active' : ''}`, type: 'button', title: item.name });
        const nameSpan = el('span', { style: 'overflow:hidden;text-overflow:ellipsis;white-space:nowrap;' }, (isAct ? '✓ ' : '') + item.name);
        const tagSpan = el('span', { class: `agy-dp-tag${item.kind === 'video' ? ' vid' : ''}` }, item.kind === 'video' ? 'VIDEO' : 'IMG');
        btn.appendChild(nameSpan);
        btn.appendChild(tagSpan);
        btn.addEventListener('click', () => {
          const patch = { [bgKey]: item.url };
          if (item.kind === 'video') patch[liveKey] = true;
          saveChatPatch(patch);
        });
        listEl.appendChild(btn);
      }
    }

    syncDockState();
  }

  function ensureObserver() {
    if (window.__AGY_CHAT_OBSERVER__ || !document.documentElement) return;
    let timer = null;
    const obs = new MutationObserver(() => {
      if (timer) return;
      timer = setTimeout(() => {
        timer = null;
        if (document.body && !document.getElementById(BG_ID)) {
          ensureBackdropDom();
        }
        if (document.body && !document.getElementById(DOCK_ID)) {
          ensureDockDom();
        }
        if (!document.getElementById(STYLE_ID)) {
          ensureStyleEl();
        }
      }, 180);
    });
    obs.observe(document.documentElement, { childList: true, subtree: true });
    window.__AGY_CHAT_OBSERVER__ = obs;
  }

  function applyDom() {
    ensureStyleEl();
    ensureBackdropDom();
    ensureDockDom();
    ensureObserver();
  }

  applyDom();
  if (!document.body || !document.documentElement) {
    document.addEventListener('DOMContentLoaded', applyDom, { once: true });
    window.addEventListener('load', applyDom, { once: true });
  }

  if (!window.__AGY_CHAT_RESUME__) {
    const syncBgVideoPlayback = () => {
      const v = document.querySelector(`#${BG_ID} video`);
      if (!v) return;
      if (document.hidden) {
        if (!v.paused) v.pause();
      } else if (v.paused) {
        v.play().catch(() => {});
      }
    };
    document.addEventListener('visibilitychange', syncBgVideoPlayback);
    window.addEventListener('focus', syncBgVideoPlayback);
    window.__AGY_CHAT_RESUME__ = syncBgVideoPlayback;
  }
})();
