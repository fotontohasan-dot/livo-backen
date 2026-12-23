// হোম পেজের পেছনের 3D: চিপ, ছক্কা, তাস, ক্রিকেট বল ও ফুটবল গেম কার্ডের পেছনে ওপর থেকে নামে বা পাশ দিয়ে যায়।
// শুধু সাজসজ্জা: ক্লিক আটকায় না, পেজ লোড শেষ হওয়ার পরে আসে, আর না চললে (পুরনো ফোন, WebGL নেই) নীরবে বাদ যায়।
(function () {
  const box = document.getElementById('hero-3d');
  if (!box || !box.dataset.three) return;
  const media = (q) => !!(window.matchMedia && window.matchMedia(q).matches);
  const net = navigator.connection || {};
  // মোশন কমানো, ডেটা সেভার, ধীর নেট বা খুব কম মেমরি: ফাইলটাই নামানো হয় না
  if (media('(prefers-reduced-motion: reduce)') || net.saveData || /2g/.test(net.effectiveType || '') || (navigator.deviceMemory || 4) < 2) return;

  const SMALL = media('(max-width: 768px)');
  const COUNT = SMALL ? 7 : 12;
  const FRAME_MS = 1000 / (SMALL ? 30 : 60);
  const CAM_Z = 14;
  const TAN = Math.tan(20 * Math.PI / 180);
  const rnd = (a, b) => a + Math.random() * (b - a);

  function start(THREE) {
    const renderer = new THREE.WebGLRenderer({ alpha: true, antialias: true, powerPreference: 'low-power' });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.5));
    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(40, 1, 0.1, 60);
    camera.position.z = CAM_Z;
    scene.add(new THREE.HemisphereLight(0xffffff, 0x2a4038, 2.1));
    const sun = new THREE.DirectionalLight(0xfff1d0, 2.6);
    sun.position.set(-4, 7, 9);
    scene.add(sun);

    function texture(w, h, draw) {
      const c = document.createElement('canvas');
      c.width = w; c.height = h;
      draw(c.getContext('2d'), w, h);
      const t = new THREE.CanvasTexture(c);
      t.colorSpace = THREE.SRGBColorSpace;
      t.anisotropy = 4;
      return t;
    }
    const shiny = (map, shininess = 60) => new THREE.MeshPhongMaterial({ map, shininess, specular: 0x555555 });

    function chip(color) {
      const face = texture(256, 256, (g) => {
        g.fillStyle = color; g.fillRect(0, 0, 256, 256);
        g.translate(128, 128);
        g.fillStyle = '#fff';
        for (let i = 0; i < 8; i++) { g.rotate(Math.PI / 4); g.fillRect(-15, -128, 30, 30); }
        g.strokeStyle = '#f0cf6a'; g.lineWidth = 6;
        g.beginPath(); g.arc(0, 0, 86, 0, 7); g.stroke();
        g.fillStyle = 'rgba(0,0,0,.22)'; g.beginPath(); g.arc(0, 0, 78, 0, 7); g.fill();
        g.fillStyle = '#ffe9a8'; g.font = 'bold 110px Georgia, serif'; g.textAlign = 'center'; g.textBaseline = 'middle';
        g.fillText('\u2660', 0, 6);
      });
      const edge = texture(512, 32, (g) => {
        g.fillStyle = color; g.fillRect(0, 0, 512, 32);
        g.fillStyle = '#fff';
        for (let i = 0; i < 8; i++) g.fillRect(i * 64 + 20, 0, 24, 32);
      });
      const top = shiny(face);
      const mesh = new THREE.Mesh(new THREE.CylinderGeometry(1, 1, 0.24, 40), [shiny(edge), top, top]);
      mesh.rotation.x = Math.PI / 2;
      return new THREE.Group().add(mesh);
    }

    function dice() {
      const geo = new THREE.BoxGeometry(1.4, 1.4, 1.4, 8, 8, 8);
      const p = geo.attributes.position; const v = new THREE.Vector3(); const core = new THREE.Vector3();
      for (let i = 0; i < p.count; i++) { // কোণগুলো গোল
        v.fromBufferAttribute(p, i);
        core.copy(v).clampScalar(-0.5, 0.5);
        v.sub(core).normalize().multiplyScalar(0.2).add(core);
        p.setXYZ(i, v.x, v.y, v.z);
      }
      geo.computeVertexNormals();
      const at = { 1: [4], 2: [0, 8], 3: [0, 4, 8], 4: [0, 2, 6, 8], 5: [0, 2, 4, 6, 8], 6: [0, 2, 3, 5, 6, 8] };
      return new THREE.Mesh(geo, [1, 6, 2, 5, 3, 4].map((n) => shiny(texture(128, 128, (g) => {
        g.fillStyle = '#e4243c'; g.fillRect(0, 0, 128, 128);
        g.fillStyle = '#fff';
        at[n].forEach((k) => { g.beginPath(); g.arc(34 + (k % 3) * 30, 34 + Math.floor(k / 3) * 30, n === 1 ? 15 : 10, 0, 7); g.fill(); });
      }), 90)));
    }

    function playingCard(rank, suit, ink) {
      const w = 1.4; const h = 2; const r = 0.14;
      const s = new THREE.Shape();
      s.moveTo(-w / 2 + r, -h / 2);
      s.lineTo(w / 2 - r, -h / 2); s.quadraticCurveTo(w / 2, -h / 2, w / 2, -h / 2 + r);
      s.lineTo(w / 2, h / 2 - r); s.quadraticCurveTo(w / 2, h / 2, w / 2 - r, h / 2);
      s.lineTo(-w / 2 + r, h / 2); s.quadraticCurveTo(-w / 2, h / 2, -w / 2, h / 2 - r);
      s.lineTo(-w / 2, -h / 2 + r); s.quadraticCurveTo(-w / 2, -h / 2, -w / 2 + r, -h / 2);
      const geo = new THREE.ShapeGeometry(s, 6);
      const p = geo.attributes.position; const uv = geo.attributes.uv;
      for (let i = 0; i < p.count; i++) uv.setXY(i, p.getX(i) / w + 0.5, p.getY(i) / h + 0.5);
      const front = texture(180, 256, (g) => {
        g.fillStyle = '#fdfdf8'; g.fillRect(0, 0, 180, 256);
        g.fillStyle = ink; g.textAlign = 'center'; g.textBaseline = 'middle';
        g.font = '110px Georgia, serif'; g.fillText(suit, 90, 134);
        for (let i = 0; i < 2; i++) {
          g.font = 'bold 40px Georgia, serif'; g.fillText(rank, 27, 32);
          g.font = '32px Georgia, serif'; g.fillText(suit, 27, 68);
          g.translate(180, 256); g.rotate(Math.PI);
        }
      });
      const back = texture(180, 256, (g) => {
        g.fillStyle = '#0d5c46'; g.fillRect(0, 0, 180, 256);
        g.strokeStyle = '#f0cf6a'; g.lineWidth = 4; g.strokeRect(14, 14, 152, 228);
        g.lineWidth = 1.5; g.beginPath();
        for (let i = -256; i < 256; i += 18) { g.moveTo(i, 14); g.lineTo(i + 228, 242); g.moveTo(i + 228, 14); g.lineTo(i, 242); }
        g.save(); g.clip(new Path2D('M14 14h152v228H14z')); g.stroke(); g.restore();
      });
      const a = new THREE.Mesh(geo, shiny(front, 30));
      const b = new THREE.Mesh(geo, shiny(back, 30));
      a.position.z = 0.012; b.rotation.y = Math.PI;
      return new THREE.Group().add(a, b);
    }

    const ball = (map, shininess) => new THREE.Mesh(new THREE.SphereGeometry(1, 36, 24), shiny(map, shininess));

    const cricketBall = () => ball(texture(512, 256, (g) => {
      g.fillStyle = '#b3141f'; g.fillRect(0, 0, 512, 256);
      g.fillStyle = '#8f0d17'; g.fillRect(0, 108, 512, 40);
      g.fillStyle = '#fff4dc';
      [112, 122, 134, 144].forEach((y) => { for (let x = 0; x < 512; x += 12) g.fillRect(x, y - 1.5, 7, 3); });
    }), 90);

    function football() { // ১২ পঞ্চভুজ + ২০ ষড়ভুজ, আসল ফুটবলের মতো
      const f = (1 + Math.sqrt(5)) / 2;
      const five = [];
      [-1, 1].forEach((a) => [-f, f].forEach((b) => five.push([0, a, b], [a, b, 0], [b, 0, a])));
      const six = [];
      [-1, 1].forEach((a) => [-1, 1].forEach((b) => { six.push([0, a / f, b * f], [a / f, b * f, 0], [b * f, 0, a / f]); [-1, 1].forEach((c) => six.push([a, b, c])); }));
      const unit = (l, k) => l.map((n) => { const d = Math.hypot(n[0], n[1], n[2]) * k; return [n[0] / d, n[1] / d, n[2] / d]; });
      const faces = unit(five, 0.9393).concat(unit(six, 0.9149));
      return ball(texture(512, 256, (g, w, h) => {
        const img = g.createImageData(w, h);
        for (let y = 0; y < h; y++) {
          const th = (y + 0.5) / h * Math.PI; const sy = Math.sin(th); const cy = Math.cos(th);
          for (let x = 0; x < w; x++) {
            const ph = x / w * 2 * Math.PI; const px = -Math.cos(ph) * sy; const pz = Math.sin(ph) * sy;
            let best = -9; let next = -9; let which = 0;
            for (let i = 0; i < 32; i++) {
              const n = faces[i]; const d = n[0] * px + n[1] * cy + n[2] * pz;
              if (d > best) { next = best; best = d; which = i; } else if (d > next) next = d;
            }
            const shade = which < 12 ? 24 : best - next < 0.018 ? 120 : 248;
            const o = (y * w + x) * 4;
            img.data[o] = img.data[o + 1] = img.data[o + 2] = shade; img.data[o + 3] = 255;
          }
        }
        g.putImageData(img, 0, 0);
      }), 50);
    }

    const make = [() => chip('#0f8f63'), football, dice, cricketBall, () => playingCard('A', '\u2660', '#14181c'), () => chip('#c3203a'), () => playingCard('K', '\u2665', '#d01f35')];
    const sources = [];
    let aspect = 1;

    // প্রতিটা জিনিস একবার করে পর্দা পার হয়, তারপর নতুন জায়গা থেকে আবার আসে
    function place(it, first) {
      const o = it.obj;
      const z = rnd(-7, 0.5);
      const halfH = TAN * (CAM_Z - z); const halfW = halfH * aspect;
      it.size = rnd(0.42, 0.62) * (SMALL ? 0.82 : 1);
      const speed = rnd(0.55, 0.95);
      const pad = it.size * 1.6;
      if (it.cross) {
        const dir = Math.random() < 0.5 ? 1 : -1;
        it.end = halfW + pad;
        it.vx = dir * speed; it.vy = rnd(-0.1, 0.05);
        o.position.set(first ? rnd(-halfW, halfW) : -dir * it.end, rnd(-0.75, 0.75) * halfH, z);
      } else {
        it.end = halfH + pad;
        it.vx = rnd(-0.12, 0.12); it.vy = -speed;
        o.position.set(rnd(-0.95, 0.95) * halfW, first ? rnd(-halfH, halfH) : it.end, z);
      }
      it.spin = [rnd(-0.6, 0.6), rnd(0.3, 0.9), rnd(-0.3, 0.3)];
      it.age = first ? -rnd(0, 1.6) : 0;
      o.rotation.set(rnd(-0.6, 0.6), rnd(-0.6, 0.6), rnd(-0.5, 0.5));
      o.scale.setScalar(0.001);
    }

    // আগের ভাসমান সবুজ বিন্দু
    const pos = new Float32Array((SMALL ? 120 : 260) * 3);
    for (let i = 0; i < pos.length; i++) pos[i] = (Math.random() - 0.5) * 22;
    const dotsGeo = new THREE.BufferGeometry();
    dotsGeo.setAttribute('position', new THREE.BufferAttribute(pos, 3));
    const dots = new THREE.Points(dotsGeo, new THREE.PointsMaterial({ size: 0.05, color: 0x00ffaa, transparent: true, opacity: 0.7 }));
    dots.position.z = -6;
    scene.add(dots);

    let width = 0; let height = 0;
    function resize() {
      const w = box.clientWidth; const h = box.clientHeight;
      if (!w || !h || (w === width && Math.abs(h - height) < 2)) return;
      width = w; height = h; aspect = w / h;
      renderer.setSize(w, h, false);
      camera.aspect = aspect;
      camera.updateProjectionMatrix();
    }
    resize();
    const items = [];
    for (let i = 0; i < COUNT; i++) {
      const k = i % make.length;
      const obj = sources[k] ? sources[k].clone() : (sources[k] = make[k]());
      const it = { obj, cross: i % 3 === 1 };
      items.push(it);
      scene.add(obj);
      place(it, true);
    }

    function step(dt) {
      dots.rotation.y += dt * 0.05; dots.rotation.x += dt * 0.025;
      items.forEach((it) => {
        const o = it.obj;
        it.age += dt;
        // সামনে "পপ" করে আসা: একটু বড় হয়ে নিজের মাপে বসে
        const k = Math.max(0, Math.min(1, it.age / 0.9)) - 1;
        o.scale.setScalar(Math.max(0.001, it.size * (1 + 2.7 * k * k * k + 1.7 * k * k)));
        o.position.x += it.vx * dt; o.position.y += it.vy * dt;
        o.rotation.x += it.spin[0] * dt; o.rotation.y += it.spin[1] * dt; o.rotation.z += it.spin[2] * dt;
        const gone = it.cross ? o.position.x * Math.sign(it.vx) > it.end : o.position.y < -it.end;
        if (gone) place(it, false);
      });
    }

    let raf = 0; let last = 0;
    function frame(now) {
      raf = requestAnimationFrame(frame);
      if (now - last < FRAME_MS - 2) return;
      const dt = Math.min(0.05, (now - last) / 1000);
      last = now;
      step(dt);
      renderer.render(scene, camera);
    }
    const run = () => { if (!raf && !document.hidden) raf = requestAnimationFrame(frame); };
    const stop = () => { cancelAnimationFrame(raf); raf = 0; };
    document.addEventListener('visibilitychange', () => (document.hidden ? stop() : run()));
    window.addEventListener('resize', resize);
    renderer.domElement.addEventListener('webglcontextlost', () => { stop(); box.replaceChildren(); });
    box.replaceChildren(renderer.domElement);
    box.classList.add('is-on');
    run();
  }

  const load = () => import(box.dataset.three).then(start).catch(() => box.replaceChildren());
  const soon = () => (window.requestIdleCallback ? window.requestIdleCallback(load, { timeout: 2500 }) : setTimeout(load, 600));
  if (document.readyState === 'complete') soon(); else window.addEventListener('load', soon, { once: true });
})();
