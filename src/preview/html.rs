use super::PreviewSession;

// ── HTML injection ──────────────────────────────────────────────────────────

/// Case-insensitive search for an ASCII needle in a string.
/// Returns the byte position in the *original* string, avoiding the
/// byte-length mismatch that `str::to_lowercase().find()` causes with
/// multi-byte Unicode characters (e.g. İ → i̇ changes byte length).
fn find_ascii_case_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    let needle_bytes = needle.as_bytes();
    let haystack_bytes = haystack.as_bytes();
    if needle_bytes.is_empty() || haystack_bytes.len() < needle_bytes.len() {
        return None;
    }
    'outer: for i in 0..=(haystack_bytes.len() - needle_bytes.len()) {
        for j in 0..needle_bytes.len() {
            if !haystack_bytes[i + j].eq_ignore_ascii_case(&needle_bytes[j]) {
                continue 'outer;
            }
        }
        return Some(i);
    }
    None
}

/// Inject live-reload script and meta tags into an HTML document.
pub(super) fn inject_into_html(html: &str, session: &PreviewSession) -> String {
    let mut result = html.to_string();

    // Build the meta tags
    let canonical = session.base_url();
    let meta_tags = session.config.metadata.to_meta_tags(&canonical);

    // Build the live-reload script
    let live_reload_script = LIVE_RELOAD_SCRIPT;

    // Inject meta tags after <head> (or at the beginning if no <head>)
    // Uses ASCII case-insensitive search on the original string to avoid
    // byte-position misalignment from to_lowercase() on multi-byte chars.
    if let Some(pos) = find_ascii_case_insensitive(&result, "<head>") {
        let insert_pos = pos + 6; // after "<head>"
        result.insert_str(insert_pos, &format!("\n{meta_tags}"));
    } else if let Some(pos) = find_ascii_case_insensitive(&result, "<html>") {
        let insert_pos = pos + 6;
        result.insert_str(insert_pos, &format!("\n<head>\n{meta_tags}</head>\n"));
    }

    // Inject live-reload script before </body> (or at the end)
    if let Some(pos) = find_ascii_case_insensitive(&result, "</body>") {
        result.insert_str(pos, live_reload_script);
    } else {
        result.push_str(live_reload_script);
    }

    result
}

/// The live-reload client script injected into HTML pages.
/// Uses postMessage to communicate with the RunBox host.
const LIVE_RELOAD_SCRIPT: &str = r#"
<script data-runbox-live-reload>
(function() {
  'use strict';
  var RUNBOX_LR = window.__RUNBOX_LIVE_RELOAD || {};
  RUNBOX_LR.connected = false;

  // Listen for reload messages from the RunBox host
  window.addEventListener('message', function(event) {
    var data = event.data;
    if (!data || !data.__runbox) return;

    switch (data.type) {
      case 'reload':
        if (data.hard) {
          window.location.reload();
        } else {
          // Soft reload — try to update CSS only
          var links = document.querySelectorAll('link[rel="stylesheet"]');
          links.forEach(function(link) {
            var href = link.href;
            if (href) {
              var url = new URL(href);
              url.searchParams.set('_rb_t', Date.now());
              link.href = url.toString();
            }
          });
        }
        break;

      case 'inject_css':
        // Hot-inject updated CSS files
        if (data.paths && data.paths.length) {
          data.paths.forEach(function(path) {
            var links = document.querySelectorAll('link[rel="stylesheet"]');
            links.forEach(function(link) {
              if (link.href && link.href.includes(path)) {
                var url = new URL(link.href);
                url.searchParams.set('_rb_t', Date.now());
                link.href = url.toString();
              }
            });
          });
        }
        break;

      case 'hmr':
        // Full reload as fallback (true HMR requires bundler support)
        window.location.reload();
        break;

      case 'navigate':
        if (data.url) {
          window.location.href = data.url;
        }
        break;

      case 'request_screenshot':
        // Auto-generate screenshot for og:image
        // In a real environment, this utilizes html2canvas or native mediaDevices API
        try {
          if (window.html2canvas) {
            window.html2canvas(document.body).then(canvas => {
                var dataUrl = canvas.toDataURL("image/png");
                window.parent.postMessage({ __runbox: true, type: 'screenshot_result', dataUrl: dataUrl }, '*');
            });
          } else {
            console.warn('[RunBox] html2canvas not found for auto-screenshot');
            // Mock response if not available in current dom
            window.parent.postMessage({ __runbox: true, type: 'screenshot_result', error: "not_available" }, '*');
          }
        } catch(e) {
          console.error(e);
        }
        break;
    }
  });

  // Notify host that we're ready for live-reload
  if (window.parent !== window) {
    window.parent.postMessage({ __runbox: true, type: 'lr_ready' }, '*');
  }

  RUNBOX_LR.connected = true;
  window.__RUNBOX_LIVE_RELOAD = RUNBOX_LR;
  console.log('[RunBox] Live reload connected');
})();
</script>
"#;
