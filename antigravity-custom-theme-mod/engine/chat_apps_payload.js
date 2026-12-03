(() => {
  const ctx = window.__AGY_CHAT_CTX__;
  if (!ctx || typeof ctx !== 'object') return;

  const STYLE_ID = 'agy-chat-theme-style';
  const BG_ID = 'agy-chat-live-bg';
  const FONT_STYLE_ID = 'agy-chat-font-style';

  const appName = String(ctx.app || '').toLowerCase();
  const cfg = ctx.config || {};
  const themes = ctx.themes || {};
  const mediaBase = String(ctx.mediaBase || '').replace(/\/+$/, '');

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

  if (!enabledForApp) {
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
  const liveVideo = cfg.chatLiveVideo === true;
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
    ? Math.max(0, Math.min(92, Number(rawAppDim)))
    : 54;
  const dimAlpha = (dimPct / 100).toFixed(2);
  const blurPx = Number.isFinite(Number(cfg.glassBlur)) ? Math.max(0, Math.min(20, Number(cfg.glassBlur))) : 4;
  const chatTextColor = /^#[0-9a-f]{3,8}$/i.test(String(cfg.chatTextColor || '').trim())
    ? String(cfg.chatTextColor).trim()
    : '#ffffff';
  const chatSubColor = '#e2e8f0';
  const chatMutedColor = '#cbd5e1';
  const bubblePct = Number.isFinite(Number(cfg.chatBubbleOpacity))
    ? Math.max(40, Math.min(95, Number(cfg.chatBubbleOpacity)))
    : 76;
  const bubbleAlpha = (bubblePct / 100).toFixed(2);
  const bubbleMeAlpha = Math.min(0.95, bubblePct / 100 + 0.10).toFixed(2);
  const laneAlpha = Math.max(0.28, Math.min(0.80, bubblePct / 100 - 0.28)).toFixed(2);
  const overlayRgb = theme.overlayRgb || '10, 8, 20';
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
        `background: radial-gradient(circle at 50% 35%, rgba(${overlayRgb}, ${(dimPct * 0.65 / 100).toFixed(2)}) 0%, rgba(${overlayRgb}, ${dimAlpha}) 100%)`,
        'pointer-events: none',
      ].join(';');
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
      --background-primary: rgba(${overlayRgb}, 0.28) !important;
      --background-secondary: rgba(${overlayRgb}, 0.42) !important;
      --background-secondary-alt: rgba(${overlayRgb}, 0.48) !important;
      --background-tertiary: rgba(${overlayRgb}, 0.54) !important;
      --background-base-low: rgba(${overlayRgb}, 0.34) !important;
      --background-base-lower: rgba(${overlayRgb}, 0.40) !important;
      --background-base-lowest: rgba(${overlayRgb}, 0.46) !important;
      --bg-base-primary: rgba(${overlayRgb}, 0.28) !important;
      --bg-base-secondary: rgba(${overlayRgb}, 0.42) !important;
      --bg-base-tertiary: rgba(${overlayRgb}, 0.54) !important;
      --bg-overlay-chat: rgba(${overlayRgb}, 0.24) !important;
      --background-surface-high: rgba(${overlayRgb}, 0.54) !important;
      --background-surface-higher: rgba(${overlayRgb}, 0.64) !important;
      --background-surface-highest: rgba(${overlayRgb}, 0.66) !important;
      --chat-background-default: transparent !important;
      --home-background: transparent !important;
      --channeltextarea-background: rgba(${overlayRgb}, 0.66) !important;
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
      background: rgba(10, 10, 18, 0.68) !important;
      background-image: none !important;
      border-right: 1px solid ${borderColor} !important;
    }
    [class*="sidebar_"], [class*="sidebarList_"], [class*="panels_"],
    [class*="members_"], [class*="membersWrap_"], [class*="nowPlayingColumn_"] {
      background: rgba(10, 10, 18, 0.62) !important;
      background-image: none !important;
      border-color: ${borderColor} !important;
    }
    [class*="container_"][class*="themed_"] {
      background-image: none !important;
    }
    [class*="chat_"] > section[class*="title_"], [class*="title_"][class*="container_"] {
      background: rgba(10, 10, 18, 0.64) !important;
      border-bottom: 1px solid ${borderColor} !important;
    }
    [class*="messagesWrapper_"], [class*="peopleList_"] {
      background: rgba(8, 10, 18, ${laneAlpha}) !important;
    }
    [class*="messageListItem_"] > [class*="message_"],
    [class*="message_"][class*="cozy_"] {
      background: rgba(10, 12, 22, ${bubbleAlpha}) !important;
      border: 1px solid rgba(255, 255, 255, 0.08) !important;
      border-radius: 10px !important;
      margin: 4px 12px 4px 10px !important;
      padding-top: 6px !important;
      padding-bottom: 6px !important;
    }
    [class*="message_"]:hover {
      background: rgba(16, 18, 32, ${bubbleMeAlpha}) !important;
    }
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
      background: rgba(12, 14, 24, ${bubbleAlpha}) !important;
      border: 1px solid ${borderColor} !important;
    }
    [class*="channelTextArea_"] [class*="scrollableContainer_"],
    form[class*="form_"] [class*="channelTextArea_"] {
      background: rgba(10, 12, 22, 0.84) !important;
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
      --surface-background: rgba(10, 10, 18, 0.52) !important;
      --surface-background-subtle: rgba(10, 10, 18, 0.62) !important;
      --surface-alt: rgba(12, 14, 24, ${bubbleAlpha}) !important;
      --surface-background-overlay: ${modalBg} !important;
      --layer-background: rgba(10, 10, 18, 0.56) !important;
      --layer-background-subtle: rgba(10, 10, 18, 0.64) !important;
      --layer-background-hover: rgba(255, 255, 255, 0.10) !important;
      --layer-background-selected: ${selectedBg} !important;
      --layer-background-CSC: rgba(10, 10, 18, 0.42) !important;
      --layer-background-pinned: rgba(10, 10, 18, 0.68) !important;
      --layer-background-leftmenu: rgba(10, 10, 18, 0.72) !important;
      --layer-background-leftmenu-hover: rgba(255, 255, 255, 0.14) !important;
      --layer-background-leftmenu-selected: ${selectedBg} !important;
      --layer-background-navbar-normal: rgba(10, 10, 18, 0.72) !important;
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
      --reaction-background: rgba(12, 14, 24, ${bubbleAlpha}) !important;
      --bg-message-info: rgba(10, 12, 22, 0.78) !important;
      --input-grey: rgba(10, 12, 22, 0.80) !important;
      --input-white: rgba(10, 12, 22, 0.80) !important;
      --input-field-bg-filled: rgba(10, 12, 22, 0.80) !important;
      --input-field-bg-filled-hover: rgba(16, 18, 32, 0.88) !important;
      --N0: rgba(10, 10, 18, 0.62) !important;
      --N10: rgba(12, 14, 24, 0.68) !important;
      --N20: rgba(14, 16, 28, 0.74) !important;
      --N50: ${chatMutedColor} !important;
      --N60: ${chatMutedColor} !important;
      --N70: ${chatSubColor} !important;
      --N80: ${chatSubColor} !important;
      --N90: ${chatTextColor} !important;
      --white: rgba(10, 10, 18, 0.62) !important;
      --background: transparent !important;
      --layer-background-subtile: rgba(10, 10, 18, 0.64) !important;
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
      background: rgba(10, 10, 18, 0.74) !important;
      border-bottom: 1px solid ${borderColor} !important;
      color: #ffffff !important;
    }
    #sidebarNav {
      background: rgba(10, 10, 18, 0.72) !important;
      border-right: 1px solid ${borderColor} !important;
    }
    #conversationList, #conversationListId, .conv-list-compact, .conv-list-semi-compact {
      background: rgba(10, 10, 18, 0.66) !important;
      border-right: 1px solid ${borderColor} !important;
    }
    #chatView, .message-view, .chat-content, .chat-view-body, #messageView {
      background: rgba(8, 10, 18, ${laneAlpha}) !important;
    }
    .chat-header, #header, .header-chat {
      background: rgba(10, 10, 18, 0.70) !important;
      border-bottom: 1px solid ${borderColor} !important;
    }
    .chat-box-bar, .chat-input-container, #chatInput {
      background: rgba(10, 12, 22, 0.84) !important;
      border-top: 1px solid ${borderColor} !important;
      color: ${chatTextColor} !important;
    }
    .card, .card--text, .bubble-message, .msg-item .card {
      background: rgba(12, 14, 24, ${bubbleAlpha}) !important;
      border: 1px solid rgba(255, 255, 255, 0.14) !important;
      color: ${chatTextColor} !important;
    }
    .card.me, .card--text.me, .bubble-message.me, .msg-item .card.me {
      background: linear-gradient(135deg, rgba(${overlayRgb}, ${bubbleMeAlpha}), rgba(28, 20, 52, ${bubbleMeAlpha})) !important;
      border: 1px solid ${borderColor} !important;
      color: ${chatTextColor} !important;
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

  function ensureStyleEl() {
    const host = document.head || document.documentElement;
    if (!host) return false;
    let st = document.getElementById(STYLE_ID);
    if (!st) {
      st = document.createElement('style');
      st.id = STYLE_ID;
      host.appendChild(st);
    }
    st.textContent = appName === 'discord' ? discordCss : zaloCss;
    return true;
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
