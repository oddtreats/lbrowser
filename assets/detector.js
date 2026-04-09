(function() {
    'use strict';

    function detectJavaContent() {
        const applets = [];
        const jnlpLinks = [];

        // Detect <applet> tags
        document.querySelectorAll('applet').forEach((el, index) => {
            const params = {};
            el.querySelectorAll('param').forEach(param => {
                const name = param.getAttribute('name');
                const value = param.getAttribute('value');
                if (name && value) {
                    params[name] = value;
                }
            });

            applets.push({
                id: `applet_${index}`,
                type: 'applet',
                code: el.getAttribute('code') || '',
                codebase: el.getAttribute('codebase') || '',
                archive: el.getAttribute('archive') || '',
                width: parseInt(el.getAttribute('width')) || 400,
                height: parseInt(el.getAttribute('height')) || 300,
                params: params
            });
        });

        // Detect <object> tags with Java
        document.querySelectorAll('object').forEach((el, index) => {
            const classid = el.getAttribute('classid') || '';
            const type = el.getAttribute('type') || '';

            const isJava = classid.toLowerCase().includes('java') ||
                          classid.toLowerCase().includes('8ad9c840') ||
                          type.toLowerCase().includes('java') ||
                          type.toLowerCase().includes('x-java');

            if (isJava) {
                const params = {};
                el.querySelectorAll('param').forEach(param => {
                    const name = param.getAttribute('name');
                    const value = param.getAttribute('value');
                    if (name && value) {
                        params[name] = value;
                    }
                });

                applets.push({
                    id: `object_${index}`,
                    type: 'object',
                    code: params['code'] || params['CODE'] || '',
                    codebase: el.getAttribute('codebase') || params['codebase'] || '',
                    archive: params['archive'] || params['ARCHIVE'] || '',
                    width: parseInt(el.getAttribute('width')) || 400,
                    height: parseInt(el.getAttribute('height')) || 300,
                    params: params
                });
            }
        });

        // Detect <embed> tags with Java
        document.querySelectorAll('embed').forEach((el, index) => {
            const type = el.getAttribute('type') || '';
            const isJava = type.toLowerCase().includes('java') ||
                          type.toLowerCase().includes('x-java');

            if (isJava) {
                applets.push({
                    id: `embed_${index}`,
                    type: 'embed',
                    code: el.getAttribute('code') || '',
                    codebase: el.getAttribute('codebase') || '',
                    archive: el.getAttribute('archive') || '',
                    width: parseInt(el.getAttribute('width')) || 400,
                    height: parseInt(el.getAttribute('height')) || 300,
                    params: {}
                });
            }
        });

        // Detect JNLP links
        document.querySelectorAll('a[href]').forEach(el => {
            const href = el.getAttribute('href');
            if (href && href.toLowerCase().endsWith('.jnlp')) {
                jnlpLinks.push({
                    href: href,
                    text: el.textContent || href
                });
            }
        });

        return {
            applets: applets,
            jnlpLinks: jnlpLinks,
            pageUrl: window.location.href
        };
    }

    // Run detection and send results to Rust via custom URI scheme
    const result = detectJavaContent();
    if (result.applets.length > 0 || result.jnlpLinks.length > 0) {
        const msg = JSON.stringify({
            type: 'java_detected',
            data: result
        });
        if (document.body) {
            const iframe = document.createElement('iframe');
            iframe.style.cssText = 'display:none;width:0;height:0;border:0';
            iframe.src = 'lbrowser://' + encodeURIComponent(msg);
            document.body.appendChild(iframe);
        }
    }
})();
