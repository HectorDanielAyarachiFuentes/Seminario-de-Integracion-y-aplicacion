/**
 * Escenas 3D 05–12: Red de nodos, problematización, tensión normativa,
 * objetivos y marco teórico de Francisco Longo.
 */
window.Presentation3D.registerScenes({
  anim_05: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.5);
      const viedmaPos = new THREE.Vector3(1.0, 0.3, 0.2);
      const nodes = [
        new THREE.Vector3(0.3, 0.1, 0.8),
        new THREE.Vector3(-0.2, 0.2, -0.1),
        new THREE.Vector3(-0.9, -0.1, 0.4),
        new THREE.Vector3(-0.4, -0.2, -0.6)
      ];

      const vNode = new THREE.Mesh(new THREE.SphereGeometry(0.2, 32, 32), ctx.marbleMat(0xfdfbf7));
      vNode.position.copy(viedmaPos);
      g.add(vNode);

      const vRing = ctx.createBrassArmillaryRing(0.32, 0.01, g);
      vRing.position.copy(viedmaPos);
      vRing.rotation.x = Math.PI / 3;

      ctx.filaments05 = [];
      nodes.forEach((pos) => {
        const pNode = new THREE.Mesh(new THREE.SphereGeometry(0.12, 24, 24), ctx.brassMat());
        pNode.position.copy(pos);
        g.add(pNode);

        const tube = new THREE.Mesh(
          new THREE.TubeGeometry(new THREE.LineCurve3(viedmaPos, pos), 20, 0.008, 8, false),
          ctx.brassMat()
        );
        g.add(tube);
        ctx.filaments05.push(tube);
      });
    },
    animate(ctx, t) {
      const g5 = ctx.scenes["anim_05"];
      if (g5) {
        g5.rotation.y = ctx.userRotation.y + Math.sin(t * 0.2) * 0.08;
        g5.rotation.x = ctx.userRotation.x;
      }
    }
  },

  anim_06: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.4);

      const topBar = new THREE.Mesh(new THREE.CylinderGeometry(0.03, 0.03, 2.2, 16), ctx.brassMat());
      topBar.rotation.z = Math.PI / 2;
      topBar.position.y = 1.3;
      g.add(topBar);

      ctx.spheres06 = [];
      const count = 7;
      for (let i = 0; i < count; i++) {
        const posX = -0.8 + (i * 1.6) / (count - 1);
        const sphere = new THREE.Mesh(
          new THREE.SphereGeometry(0.11, 24, 24),
          i % 2 === 0 ? ctx.marbleMat() : ctx.brassMat()
        );
        sphere.position.set(posX, 0.1, 0);
        g.add(sphere);

        const stringLine = new THREE.Line(
          new THREE.BufferGeometry().setFromPoints([
            new THREE.Vector3(posX, 1.3, 0),
            new THREE.Vector3(posX, 0.1, 0)
          ]),
          new THREE.LineBasicMaterial({ color: 0x94a3b8 })
        );
        g.add(stringLine);
        ctx.spheres06.push({ mesh: sphere, line: stringLine, x: posX, freq: 1.2 + i * 0.1 });
      }
    },
    animate(ctx, t) {
      if (ctx.spheres06) {
        ctx.spheres06.forEach((s) => {
          s.mesh.position.z = Math.sin(t * s.freq) * 0.12;
        });
      }
    }
  },

  anim_07: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.4);

      const post = new THREE.Mesh(new THREE.CylinderGeometry(0.08, 0.12, 2.1, 24), ctx.marbleMat());
      post.position.y = 0.05;
      g.add(post);

      ctx.beam07 = new THREE.Group();
      const beamBar = new THREE.Mesh(new THREE.CylinderGeometry(0.025, 0.025, 2.2, 16), ctx.brassMat());
      beamBar.rotation.z = Math.PI / 2;
      ctx.beam07.add(beamBar);

      [-1.0, 1.0].forEach((posX, idx) => {
        const panGroup = new THREE.Group();
        const panMesh = new THREE.Mesh(
          new THREE.CylinderGeometry(0.35, 0.05, 0.08, 32),
          ctx.brassMat(idx === 0 ? 0xc5a059 : 0xd4af37)
        );
        panMesh.position.y = -0.65;
        panGroup.add(panMesh);

        panGroup.add(new THREE.Line(
          new THREE.BufferGeometry().setFromPoints([
            new THREE.Vector3(0, 0, 0),
            new THREE.Vector3(0, -0.65, 0)
          ]),
          new THREE.LineBasicMaterial({ color: 0xc5a059 })
        ));

        panGroup.position.set(posX, 0, 0);
        ctx.beam07.add(panGroup);
        if (idx === 0) ctx.panLeft07 = panGroup;
        else ctx.panRight07 = panGroup;
      });

      ctx.beam07.position.y = 1.05;
      g.add(ctx.beam07);
    },
    animate(ctx, t) {
      if (ctx.beam07) ctx.beam07.rotation.z = Math.sin(t * 0.8) * 0.08;
    }
  },

  anim_08: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.35);
      ctx.astrolabeRing08 = ctx.createBrassArmillaryRing(1.2, 0.03, g);

      [-1, 1].forEach((d) => {
        g.add(new THREE.Mesh(
          new THREE.BoxGeometry(d === -1 ? 2.3 : 0.02, 0.02, d === 1 ? 2.3 : 0.02),
          ctx.brassMat()
        ));
      });

      const disc = new THREE.Mesh(new THREE.CylinderGeometry(1.05, 1.05, 0.02, 32), ctx.glassMat());
      disc.rotation.x = Math.PI / 2;
      g.add(disc);

      ctx.alidada08 = new THREE.Mesh(new THREE.BoxGeometry(0.08, 1.8, 0.04), ctx.brassMat(0xe8cf8d));
      g.add(ctx.alidada08);
    },
    animate(ctx, t) {
      if (ctx.alidada08) ctx.alidada08.rotation.z = t * 0.15;
    }
  },

  anim_09: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.4);
      ctx.tablets09 = [];

      for (let i = 0; i < 4; i++) {
        const tablet = new THREE.Group();
        tablet.add(new THREE.Mesh(new THREE.BoxGeometry(0.55, 0.95, 0.03), ctx.brassMat()));

        const frame = new THREE.Mesh(new THREE.BoxGeometry(0.59, 0.99, 0.02), ctx.marbleMat());
        frame.position.z = -0.01;
        tablet.add(frame);

        tablet.userData = { angle: (i * Math.PI) / 2 };
        g.add(tablet);
        ctx.tablets09.push(tablet);
      }
    },
    animate(ctx, t) {
      if (ctx.tablets09) {
        ctx.tablets09.forEach((tb) => {
          const a = tb.userData.angle + t * 0.06;
          tb.position.set(Math.cos(a) * 0.9, 0, Math.sin(a) * 0.9);
          tb.rotation.y = -a + Math.PI / 2;
        });
      }
    }
  },

  anim_10: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.4);

      ctx.heptagon10 = new THREE.Mesh(new THREE.CylinderGeometry(0.7, 0.8, 1.4, 7), ctx.marbleMat(0xfaf8f5));
      g.add(ctx.heptagon10);

      ctx.ring10 = ctx.createBrassArmillaryRing(1.35, 0.02, g);
      ctx.ring10.rotation.x = Math.PI / 3;

      const crown = new THREE.Mesh(new THREE.ConeGeometry(0.5, 0.4, 7), ctx.brassMat());
      crown.position.y = 0.9;
      g.add(crown);
    },
    animate(ctx, t) {
      if (ctx.heptagon10) ctx.heptagon10.rotation.y = t * 0.08;
      if (ctx.ring10) ctx.ring10.rotation.z = t * 0.1;
    }
  },

  anim_11: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.5);

      const stand = new THREE.Mesh(new THREE.CylinderGeometry(0.08, 0.16, 1.3, 24), ctx.marbleMat());
      stand.position.y = -0.45;
      g.add(stand);

      ctx.frame11 = new THREE.Mesh(new THREE.TorusGeometry(1.2, 0.02, 16, 64), ctx.brassMat());
      ctx.frame11.position.y = 0.35;
      g.add(ctx.frame11);
    },
    animate(ctx, t) {
      if (ctx.frame11) ctx.frame11.rotation.z = t * 0.05;
    }
  },

  anim_12: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.5);
      ctx.steps12 = [];

      for (let i = 0; i < 4; i++) {
        const step = new THREE.Group();
        const height = 0.6 + i * 0.35;

        const block = new THREE.Mesh(new THREE.BoxGeometry(0.3, height, 0.3), ctx.marbleMat());
        block.position.y = -0.9 + height / 2;
        step.add(block);

        const rim = new THREE.Mesh(new THREE.BoxGeometry(0.32, 0.04, 0.32), ctx.brassMat());
        rim.position.y = -0.9 + height + 0.02;
        step.add(rim);

        step.position.set(-0.75 + i * 0.5, 0, 0);
        g.add(step);
        ctx.steps12.push(step);
      }
    },
    animate(ctx, t) {
      const g12 = ctx.scenes["anim_12"];
      if (g12) {
        g12.rotation.y = ctx.userRotation.y + Math.sin(t * 0.3) * 0.06;
        g12.rotation.x = ctx.userRotation.x;
      }
    }
  }
});
