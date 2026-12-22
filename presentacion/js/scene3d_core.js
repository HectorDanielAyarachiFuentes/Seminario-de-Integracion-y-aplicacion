/**
 * =============================================================================
 * NÚCLEO DEL MOTOR GRÁFICO 3D ACADÉMICO — PRESENTACIÓN DE TESINA
 * Universidad Nacional del Comahue — CURZAS
 * =============================================================================
 * Gestiona el renderer Three.js, iluminación de galería, materiales nobles,
 * carga perezosa (lazy) de cada escultura y el bucle de animación unificado.
 */

class Presentation3D {
  static builders = {};
  static animators = {};

  /** Registra constructores y animadores modulares de escenas 3D. */
  static registerScenes(defs) {
    for (const [id, def] of Object.entries(defs)) {
      if (def.build) this.builders[id] = def.build;
      if (def.animate) this.animators[id] = def.animate;
    }
  }

  constructor(canvasElement) {
    this.canvas = canvasElement;
    this.currentSceneId = "anim_01";
    this.scenes = {};
    this.animTime = 0;

    this.userRotation = { x: 0, y: 0 };
    this.targetUserRotation = { x: 0, y: 0 };
    this.userZoom = 0;
    this.targetUserZoom = 0;
    this.userPan = { x: 0, y: 0 };
    this.targetUserPan = { x: 0, y: 0 };

    this.isDragging = false;
    this.previousPointerPos = { x: 0, y: 0 };
    this.dragButton = 0;

    this.cameraTargets = {
      anim_01: { pos: [2.3, 1.4, 6.8], lookAt: [1.4, 0.2, 0] },
      anim_02: { pos: [2.2, 1.6, 6.5], lookAt: [1.3, 0.1, 0] },
      anim_03: { pos: [2.4, 1.2, 6.8], lookAt: [1.4, 0.0, 0] },
      anim_04: { pos: [1.8, 3.2, 5.4], lookAt: [1.5, -0.4, 0.1] },
      anim_05: { pos: [2.1, 2.2, 5.6], lookAt: [1.2, 0.0, 0] },
      anim_06: { pos: [2.0, 1.4, 6.5], lookAt: [1.2, 0.1, 0] },
      anim_07: { pos: [2.2, 1.5, 6.2], lookAt: [1.3, 0.1, 0] },
      anim_08: { pos: [2.3, 1.8, 6.4], lookAt: [1.3, 0.1, 0] },
      anim_09: { pos: [2.1, 1.4, 6.2], lookAt: [1.2, 0.0, 0] },
      anim_10: { pos: [2.2, 1.6, 6.0], lookAt: [1.3, 0.1, 0] },
      anim_11: { pos: [2.6, 1.3, 7.2], lookAt: [1.6, 0.0, 0] },
      anim_12: { pos: [2.3, 1.7, 6.0], lookAt: [1.3, 0.1, 0] },
      anim_13: { pos: [2.2, 1.8, 6.4], lookAt: [1.3, 0.1, 0] },
      anim_14: { pos: [2.4, 1.5, 6.8], lookAt: [1.4, 0.0, 0] },
      anim_15: { pos: [2.1, 1.6, 6.2], lookAt: [1.2, 0.1, 0] },
      anim_16: { pos: [2.3, 1.8, 6.4], lookAt: [1.3, 0.1, 0] },
      anim_17: { pos: [2.2, 1.6, 6.0], lookAt: [1.2, 0.1, 0] },
      anim_18: { pos: [2.1, 1.8, 6.2], lookAt: [1.2, 0.1, 0] },
      anim_19: { pos: [2.3, 2.2, 6.5], lookAt: [1.3, 0.2, 0] },
      anim_20: { pos: [2.0, 1.4, 6.8], lookAt: [1.2, 0.1, 0] }
    };

    this.currentCamPos = new THREE.Vector3(2.3, 1.4, 6.8);
    this.targetCamPos = new THREE.Vector3(2.3, 1.4, 6.8);
    this.currentLookAt = new THREE.Vector3(1.4, 0.2, 0);
    this.targetLookAt = new THREE.Vector3(1.4, 0.2, 0);

    this.init();
  }

  init() {
    this.scene = new THREE.Scene();
    this.scene.fog = new THREE.FogExp2(0xf4f6f9, 0.038);

    this.camera = new THREE.PerspectiveCamera(40, window.innerWidth / window.innerHeight, 0.1, 100);
    this.camera.position.copy(this.currentCamPos);
    this.updateCameraViewOffset();

    this.renderer = new THREE.WebGLRenderer({
      canvas: this.canvas,
      antialias: true,
      alpha: true,
      powerPreference: "high-performance"
    });
    this.renderer.setSize(window.innerWidth, window.innerHeight);
    this.renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    this.renderer.setClearColor(0xf4f6f9, 1);
    this.renderer.toneMapping = THREE.ACESFilmicToneMapping;
    this.renderer.toneMappingExposure = 1.05;
    this.renderer.shadowMap.enabled = true;
    this.renderer.shadowMap.type = THREE.PCFSoftShadowMap;

    this.setupMuseumLighting();
    this.createAtmosphericMotes();

    const first = this.ensureScene(this.currentSceneId);
    if (first) first.visible = true;

    this.setupInteractiveControls();

    window.addEventListener("resize", () => this.onWindowResize());
    this.clock = new THREE.Clock();
    this.animate();
  }

  ensureScene(sceneId) {
    if (this.scenes[sceneId]) return this.scenes[sceneId];
    const builder = Presentation3D.builders[sceneId];
    if (!builder) return null;

    const group = new THREE.Group();
    group.position.set(1.6, 0, 0);
    group.visible = false;
    this.scenes[sceneId] = group;
    this.scene.add(group);
    builder(this, group);
    return group;
  }

  setupMuseumLighting() {
    const amb = new THREE.AmbientLight(0xffffff, 0.95);
    this.scene.add(amb);

    this.keyLight = new THREE.DirectionalLight(0xfff5e6, 1.35);
    this.keyLight.position.set(5, 9, 6);
    this.keyLight.castShadow = true;
    this.keyLight.shadow.mapSize.set(1024, 1024);
    this.scene.add(this.keyLight);

    const fill = new THREE.DirectionalLight(0xdbeafe, 0.55);
    fill.position.set(-6, 2, 4);
    this.scene.add(fill);

    this.rimLight = new THREE.PointLight(0xb8860b, 0.9, 18);
    this.rimLight.position.set(3, 4, -4);
    this.scene.add(this.rimLight);

    const bounce = new THREE.HemisphereLight(0xffffff, 0xe2e8f0, 0.7);
    this.scene.add(bounce);
  }

  createAtmosphericMotes() {
    const count = 180;
    const geo = new THREE.BufferGeometry();
    const pos = new Float32Array(count * 3);

    for (let i = 0; i < count; i++) {
      pos[i * 3] = (Math.random() - 0.5) * 24;
      pos[i * 3 + 1] = (Math.random() - 0.5) * 16;
      pos[i * 3 + 2] = (Math.random() - 0.5) * 16;
    }

    geo.setAttribute("position", new THREE.BufferAttribute(pos, 3));

    const mat = new THREE.PointsMaterial({
      color: 0xb8860b,
      size: 0.022,
      transparent: true,
      opacity: 0.22,
      sizeAttenuation: true
    });

    this.dustParticles = new THREE.Points(geo, mat);
    this.scene.add(this.dustParticles);
  }

  marbleMat(color = 0xfcfbf9, opts = {}) {
    return new THREE.MeshStandardMaterial({ color, roughness: 0.32, metalness: 0.02, ...opts });
  }

  brassMat(color = 0xb8860b, opts = {}) {
    return new THREE.MeshStandardMaterial({ color, roughness: 0.22, metalness: 0.9, ...opts });
  }

  bronzeMat(color = 0x5a4329, opts = {}) {
    return new THREE.MeshStandardMaterial({ color, roughness: 0.35, metalness: 0.85, ...opts });
  }

  graniteMat(color = 0x242d3d, opts = {}) {
    return new THREE.MeshStandardMaterial({ color, roughness: 0.38, metalness: 0.15, ...opts });
  }

  glassMat(color = 0xdde6ed, opts = {}) {
    return new THREE.MeshPhysicalMaterial({
      color,
      roughness: 0.1,
      metalness: 0.05,
      transmission: 0.82,
      transparent: true,
      opacity: 0.78,
      clearcoat: 1.0,
      clearcoatRoughness: 0.08,
      ...opts
    });
  }

  createMuseumPlinth(parent, radius = 1.4, height = 0.18) {
    const plinth = new THREE.Group();

    const baseGeo = new THREE.CylinderGeometry(radius, radius * 1.06, height, 48);
    const baseMesh = new THREE.Mesh(baseGeo, this.graniteMat());
    baseMesh.position.y = -1.2;
    plinth.add(baseMesh);

    const rimGeo = new THREE.TorusGeometry(radius * 0.98, 0.015, 16, 64);
    const rimMesh = new THREE.Mesh(rimGeo, this.brassMat());
    rimMesh.rotation.x = Math.PI / 2;
    rimMesh.position.y = -1.2 + height / 2;
    plinth.add(rimMesh);

    parent.add(plinth);
    return plinth;
  }

  createBrassArmillaryRing(radius, tube = 0.018, parent) {
    const geo = new THREE.TorusGeometry(radius, tube, 24, 96);
    const mesh = new THREE.Mesh(geo, this.brassMat());
    parent.add(mesh);
    return mesh;
  }

  createLabelSprite(title, subtitle = "", color = "#0f2d59", isMain = false, customScale = null) {
    const canvas = document.createElement("canvas");
    canvas.width = 440;
    canvas.height = 130;
    const ctx = canvas.getContext("2d");

    const x = 10, y = 10, w = 420, h = 110, r = 20;
    ctx.fillStyle = isMain ? "rgba(255, 255, 255, 0.98)" : "rgba(255, 255, 255, 0.94)";
    ctx.strokeStyle = isMain ? "#b8860b" : "rgba(15, 45, 89, 0.45)";
    ctx.lineWidth = isMain ? 4 : 2.5;

    ctx.beginPath();
    ctx.moveTo(x + r, y);
    ctx.lineTo(x + w - r, y);
    ctx.quadraticCurveTo(x + w, y, x + w, y + r);
    ctx.lineTo(x + w, y + h - r);
    ctx.quadraticCurveTo(x + w, y + h, x + w - r, y + h);
    ctx.lineTo(x + r, y + h);
    ctx.quadraticCurveTo(x, y + h, x, y + h - r);
    ctx.lineTo(x, y + r);
    ctx.quadraticCurveTo(x, y, x + r, y);
    ctx.closePath();
    ctx.fill();
    ctx.stroke();

    ctx.font = isMain ? "bold 26px 'Cinzel', Georgia, serif" : "bold 23px 'Inter', Arial, sans-serif";
    ctx.fillStyle = color;
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.fillText(title, 220, subtitle ? 48 : 65);

    if (subtitle) {
      ctx.font = "600 16px 'Inter', Arial, sans-serif";
      ctx.fillStyle = isMain ? "#b8860b" : "#475569";
      ctx.fillText(subtitle, 220, 82);
    }

    const texture = new THREE.CanvasTexture(canvas);
    texture.minFilter = THREE.LinearFilter;
    const spriteMat = new THREE.SpriteMaterial({
      map: texture,
      transparent: true,
      depthTest: true,
      depthWrite: false
    });
    const sprite = new THREE.Sprite(spriteMat);
    if (customScale) {
      sprite.scale.set(customScale.x, customScale.y, 1);
    } else {
      sprite.scale.set(isMain ? 0.72 : 0.52, isMain ? 0.22 : 0.16, 1);
    }
    return sprite;
  }

  setupInteractiveControls() {
    this.canvas.style.cursor = "grab";

    this.canvas.addEventListener("wheel", (e) => {
      e.preventDefault();
      const zoomSpeed = 0.0035;
      this.targetUserZoom = Math.max(-4.2, Math.min(6.5, this.targetUserZoom + e.deltaY * zoomSpeed));
    }, { passive: false });

    this.canvas.addEventListener("pointerdown", (e) => {
      this.isDragging = true;
      this.dragButton = e.button;
      this.previousPointerPos = { x: e.clientX, y: e.clientY };
      this.canvas.style.cursor = "grabbing";
      try {
        this.canvas.setPointerCapture(e.pointerId);
      } catch (_) {}
    });

    window.addEventListener("pointermove", (e) => {
      if (!this.isDragging) return;
      const deltaX = e.clientX - this.previousPointerPos.x;
      const deltaY = e.clientY - this.previousPointerPos.y;
      this.previousPointerPos = { x: e.clientX, y: e.clientY };

      if (this.dragButton === 0 && !e.shiftKey) {
        this.targetUserRotation.y += deltaX * 0.009;
        this.targetUserRotation.x = Math.max(-0.85, Math.min(0.85, this.targetUserRotation.x + deltaY * 0.007));
      } else {
        this.targetUserPan.x += deltaX * 0.0045;
        this.targetUserPan.y -= deltaY * 0.0045;
      }
    });

    const stopDragging = (e) => {
      if (this.isDragging) {
        this.isDragging = false;
        this.canvas.style.cursor = "grab";
        try {
          this.canvas.releasePointerCapture(e.pointerId);
        } catch (_) {}
      }
    };

    window.addEventListener("pointerup", stopDragging);
    window.addEventListener("pointercancel", stopDragging);

    this.canvas.addEventListener("dblclick", () => this.resetUserControls());
    this.canvas.addEventListener("contextmenu", (e) => e.preventDefault());
  }

  resetUserControls() {
    this.targetUserRotation.x = 0;
    this.targetUserRotation.y = 0;
    this.targetUserZoom = 0;
    this.targetUserPan.x = 0;
    this.targetUserPan.y = 0;
  }

  switchScene(newSceneId) {
    if (this.currentSceneId === newSceneId) return;

    const oldG = this.scenes[this.currentSceneId];
    const newG = this.ensureScene(newSceneId);

    if (oldG) {
      oldG.visible = false;
      oldG.rotation.set(0, 0, 0);
      oldG.position.set(1.6, 0, 0);
    }
    if (newG) {
      newG.visible = true;
      newG.rotation.set(0, 0, 0);
      newG.position.set(1.6, 0, 0);
    }

    this.currentSceneId = newSceneId;
    this.resetUserControls();

    const target = this.cameraTargets[newSceneId];
    if (target) {
      this.targetCamPos.set(...target.pos);
      this.targetLookAt.set(...target.lookAt);
    }
  }

  onWindowResize() {
    this.camera.aspect = window.innerWidth / window.innerHeight;
    this.updateCameraViewOffset();
    this.renderer.setSize(window.innerWidth, window.innerHeight);
  }

  updateCameraViewOffset() {
    const w = window.innerWidth;
    const h = window.innerHeight;
    if (w > 960) {
      const shiftX = -Math.round(w * 0.16);
      this.camera.setViewOffset(w, h, shiftX, 0, w, h);
    } else {
      this.camera.clearViewOffset();
      this.camera.updateProjectionMatrix();
    }
  }

  animate() {
    requestAnimationFrame(() => this.animate());

    const t = this.clock.getElapsedTime();

    this.userRotation.x += (this.targetUserRotation.x - this.userRotation.x) * 0.08;
    this.userRotation.y += (this.targetUserRotation.y - this.userRotation.y) * 0.08;
    this.userZoom += (this.targetUserZoom - this.userZoom) * 0.08;
    this.userPan.x += (this.targetUserPan.x - this.userPan.x) * 0.08;
    this.userPan.y += (this.targetUserPan.y - this.userPan.y) * 0.08;

    const camDir = new THREE.Vector3().subVectors(this.targetCamPos, this.targetLookAt).normalize();
    const baseDist = this.targetCamPos.distanceTo(this.targetLookAt);
    const effectiveDist = Math.max(2.2, Math.min(12.5, baseDist + this.userZoom));

    const desiredCamPos = new THREE.Vector3()
      .copy(this.targetLookAt)
      .addScaledVector(camDir, effectiveDist);
    desiredCamPos.x += this.userPan.x;
    desiredCamPos.y += this.userPan.y;

    const desiredLookAt = new THREE.Vector3()
      .copy(this.targetLookAt)
      .add(new THREE.Vector3(this.userPan.x, this.userPan.y, 0));

    this.currentCamPos.lerp(desiredCamPos, 0.045);
    this.currentLookAt.lerp(desiredLookAt, 0.045);
    this.camera.position.copy(this.currentCamPos);
    this.camera.lookAt(this.currentLookAt);

    if (this.dustParticles) {
      this.dustParticles.rotation.y = t * 0.006;
    }

    const activeGroup = this.scenes[this.currentSceneId];
    if (activeGroup) {
      activeGroup.position.x = 1.6 + this.userPan.x;
      activeGroup.position.y = this.userPan.y;
      activeGroup.rotation.y = this.userRotation.y;
      activeGroup.rotation.x = this.userRotation.x;
    }

    const animator = Presentation3D.animators[this.currentSceneId];
    if (animator) {
      animator(this, t);
    }

    this.renderer.render(this.scene, this.camera);
  }
}

window.Presentation3D = Presentation3D;
