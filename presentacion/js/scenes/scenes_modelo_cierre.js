/**
 * Escenas 3D 13–20: Modelo 360°, anonimato, PES Matus, poligobernanza,
 * metodología, factibilidad, vacancia disciplinar y cierre institucional.
 */
window.Presentation3D.registerScenes({
  anim_13: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.4);

      g.add(new THREE.Mesh(new THREE.CylinderGeometry(0.04, 0.08, 2.2, 16), ctx.marbleMat()));

      ctx.gyroRing13 = ctx.createBrassArmillaryRing(1.3, 0.02, g);
      ctx.gyroRing13.rotation.x = Math.PI / 2.5;

      ctx.quadSpheres13 = [];
      for (let i = 0; i < 4; i++) {
        const sp = new THREE.Mesh(
          new THREE.SphereGeometry(0.14, 24, 24),
          i % 2 === 0 ? ctx.marbleMat(0xfdfbf7) : ctx.brassMat()
        );
        g.add(sp);
        ctx.quadSpheres13.push({ mesh: sp, angle: (i * Math.PI) / 2 });
      }
    },
    animate(ctx, t) {
      if (ctx.gyroRing13) ctx.gyroRing13.rotation.z = t * 0.12;
      if (ctx.quadSpheres13) {
        ctx.quadSpheres13.forEach((q) => {
          const a = q.angle + t * 0.15;
          q.mesh.position.set(Math.cos(a) * 1.05, Math.sin(a) * 0.3, Math.sin(a) * 1.05);
        });
      }
    }
  },

  anim_14: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.5);

      ctx.dome14 = new THREE.Mesh(
        new THREE.IcosahedronGeometry(1.25, 2),
        ctx.glassMat(0xf8fafc, { opacity: 0.82 })
      );
      g.add(ctx.dome14);

      ctx.ribs14 = new THREE.Mesh(
        new THREE.IcosahedronGeometry(1.26, 2),
        new THREE.MeshStandardMaterial({
          color: 0xc5a059,
          wireframe: true,
          roughness: 0.3,
          metalness: 0.85
        })
      );
      g.add(ctx.ribs14);

      g.add(new THREE.Mesh(new THREE.OctahedronGeometry(0.28, 1), ctx.brassMat(0xe8cf8d)));
    },
    animate(ctx, t) {
      if (ctx.dome14) ctx.dome14.rotation.y = t * 0.05;
      if (ctx.ribs14) ctx.ribs14.rotation.y = -t * 0.04;
    }
  },

  anim_15: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.4);
      ctx.nodes15 = [];

      for (let i = 0; i < 3; i++) {
        const a = (i * 2 * Math.PI) / 3 - Math.PI / 2;
        const sphere = new THREE.Mesh(
          new THREE.DodecahedronGeometry(0.2, 1),
          i === 1 ? ctx.marbleMat() : ctx.brassMat()
        );
        sphere.position.set(Math.cos(a) * 1.15, 0, Math.sin(a) * 1.15);
        g.add(sphere);
        ctx.nodes15.push(sphere);
      }

      for (let i = 0; i < 3; i++) {
        const next = (i + 1) % 3;
        const a1 = (i * 2 * Math.PI) / 3 - Math.PI / 2;
        const a2 = (next * 2 * Math.PI) / 3 - Math.PI / 2;
        const p1 = new THREE.Vector3(Math.cos(a1) * 1.15, 0, Math.sin(a1) * 1.15);
        const p2 = new THREE.Vector3(Math.cos(a2) * 1.15, 0, Math.sin(a2) * 1.15);
        g.add(new THREE.Mesh(
          new THREE.TubeGeometry(new THREE.LineCurve3(p1, p2), 10, 0.015, 8, false),
          ctx.brassMat()
        ));
      }
    },
    animate(ctx, t) {
      const g15 = ctx.scenes["anim_15"];
      if (g15) {
        g15.rotation.y = ctx.userRotation.y + t * 0.06;
        g15.rotation.x = ctx.userRotation.x;
      }
    }
  },

  anim_16: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.4);
      ctx.tensegrity16 = new THREE.Group();

      for (let i = 0; i < 3; i++) {
        const bar = new THREE.Mesh(new THREE.CylinderGeometry(0.035, 0.035, 1.8, 16), ctx.brassMat());
        bar.rotation.x = Math.PI / 3;
        bar.rotation.y = (i * 2 * Math.PI) / 3;
        ctx.tensegrity16.add(bar);
      }
      g.add(ctx.tensegrity16);

      const ring = ctx.createBrassArmillaryRing(1.2, 0.012, g);
      ring.rotation.x = Math.PI / 2;
    },
    animate(ctx, t) {
      if (ctx.tensegrity16) ctx.tensegrity16.rotation.y = t * 0.08;
    }
  },

  anim_17: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.4);

      const tripod = new THREE.Mesh(new THREE.CylinderGeometry(0.04, 0.16, 1.2, 3), ctx.marbleMat());
      tripod.position.y = -0.55;
      g.add(tripod);

      ctx.prism17 = new THREE.Mesh(new THREE.CylinderGeometry(0.45, 0.45, 0.9, 3), ctx.glassMat(0xffffff));
      ctx.prism17.position.y = 0.4;
      g.add(ctx.prism17);

      const ring = ctx.createBrassArmillaryRing(0.85, 0.015, g);
      ring.position.y = 0.4;
      ring.rotation.x = Math.PI / 2;
    },
    animate(ctx, t) {
      if (ctx.prism17) ctx.prism17.rotation.y = t * 0.1;
    }
  },

  anim_18: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.4);
      const R = 1.2;
      ctx.pentGroup18 = new THREE.Group();

      for (let i = 0; i < 5; i++) {
        const a = (i * 2 * Math.PI) / 5 - Math.PI / 2;
        const x = Math.cos(a) * R;
        const y = Math.sin(a) * R;

        ctx.pentGroup18.add(new THREE.Mesh(
          new THREE.TubeGeometry(
            new THREE.LineCurve3(new THREE.Vector3(0, 0, 0), new THREE.Vector3(x, y, 0)),
            8, 0.015, 8, false
          ),
          ctx.brassMat()
        ));

        const dot = new THREE.Mesh(new THREE.SphereGeometry(0.09, 16, 16), ctx.marbleMat());
        dot.position.set(x, y, 0);
        ctx.pentGroup18.add(dot);
      }

      ctx.pentGroup18.position.y = 0.2;
      g.add(ctx.pentGroup18);
    },
    animate(ctx, t) {
      if (ctx.pentGroup18) ctx.pentGroup18.rotation.z = t * 0.05;
    }
  },

  anim_19: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.4);
      ctx.tower19 = new THREE.Group();

      const shaft = new THREE.Mesh(new THREE.CylinderGeometry(0.3, 0.45, 1.8, 24), ctx.marbleMat());
      shaft.position.y = -0.05;
      ctx.tower19.add(shaft);

      const lantern = new THREE.Mesh(new THREE.CylinderGeometry(0.25, 0.25, 0.45, 8), ctx.glassMat());
      lantern.position.y = 1.0;
      ctx.tower19.add(lantern);

      const dome = new THREE.Mesh(
        new THREE.SphereGeometry(0.28, 16, 16, 0, Math.PI * 2, 0, Math.PI / 2),
        ctx.brassMat()
      );
      dome.position.y = 1.22;
      ctx.tower19.add(dome);
      g.add(ctx.tower19);
    },
    animate(ctx, t) {
      if (ctx.tower19) ctx.tower19.rotation.y = t * 0.08;
    }
  },

  anim_20: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.5);
      ctx.medal20 = new THREE.Group();

      const disc = new THREE.Mesh(new THREE.CylinderGeometry(1.05, 1.05, 0.12, 48), ctx.brassMat(0xd4af37));
      disc.rotation.x = Math.PI / 2;
      ctx.medal20.add(disc);

      ctx.medal20.add(new THREE.Mesh(new THREE.TorusGeometry(1.15, 0.03, 16, 64), ctx.brassMat(0xe8cf8d)));

      const innerEmblem = new THREE.Mesh(new THREE.CylinderGeometry(0.7, 0.7, 0.16, 32), ctx.marbleMat(0xfdfbf7));
      innerEmblem.rotation.x = Math.PI / 2;
      ctx.medal20.add(innerEmblem);

      ctx.medal20.position.y = 0.2;
      g.add(ctx.medal20);
    },
    animate(ctx, t) {
      if (ctx.medal20) ctx.medal20.rotation.y = t * 0.12;
    }
  }
});
