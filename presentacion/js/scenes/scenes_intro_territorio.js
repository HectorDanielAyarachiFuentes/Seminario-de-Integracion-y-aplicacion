/**
 * Escenas 3D 01–04: Apertura institucional, valor público, marco normativo
 * y maqueta geodésica de la República Argentina y Río Negro.
 */
window.Presentation3D.registerScenes({
  anim_01: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.4);

      const column = new THREE.Mesh(
        new THREE.CylinderGeometry(0.08, 0.14, 0.8, 32),
        ctx.marbleMat(0xf5f3ee)
      );
      column.position.y = -0.7;
      g.add(column);

      ctx.core01 = new THREE.Mesh(
        new THREE.SphereGeometry(0.55, 48, 48),
        ctx.marbleMat(0xfdfbf7)
      );
      g.add(ctx.core01);

      ctx.rings01 = [
        ctx.createBrassArmillaryRing(1.15, 0.016, g),
        ctx.createBrassArmillaryRing(1.45, 0.016, g),
        ctx.createBrassArmillaryRing(1.75, 0.018, g)
      ];

      const axis = new THREE.Mesh(
        new THREE.CylinderGeometry(0.02, 0.02, 2.3, 16),
        ctx.brassMat()
      );
      g.add(axis);
      ctx.axis01 = axis;
    },
    animate(ctx, t) {
      if (ctx.core01) ctx.core01.rotation.y = t * 0.08;
      if (ctx.rings01) {
        ctx.rings01[0].rotation.x = t * 0.12;
        ctx.rings01[1].rotation.y = t * 0.10;
        ctx.rings01[2].rotation.z = t * 0.08;
      }
    }
  },

  anim_02: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.35);

      ctx.core02 = new THREE.Mesh(
        new THREE.DodecahedronGeometry(0.48, 2),
        ctx.glassMat(0xf8fafc)
      );
      g.add(ctx.core02);

      ctx.rings02 = [];
      const radii = [0.85, 1.25, 1.65];
      radii.forEach((r, idx) => {
        const ring = ctx.createBrassArmillaryRing(r, 0.015, g);
        ring.rotation.x = Math.PI / 2;
        ring.position.y = -0.3 + idx * 0.35;
        ctx.rings02.push(ring);
      });
    },
    animate(ctx, t) {
      if (ctx.core02) ctx.core02.rotation.y = t * 0.1;
      if (ctx.rings02) {
        ctx.rings02.forEach((r, idx) => {
          r.rotation.z = t * (0.05 + idx * 0.03);
        });
      }
    }
  },

  anim_03: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.5);
      ctx.pillars03 = [];
      const colPositions = [-0.9, 0, 0.9];

      colPositions.forEach((posX) => {
        const col = new THREE.Group();
        col.add(new THREE.Mesh(new THREE.CylinderGeometry(0.16, 0.18, 0.12, 24), ctx.brassMat()));

        const fuste = new THREE.Mesh(new THREE.CylinderGeometry(0.1, 0.12, 1.8, 24), ctx.marbleMat());
        fuste.position.y = 0.96;
        col.add(fuste);

        const cap = new THREE.Mesh(new THREE.CylinderGeometry(0.18, 0.1, 0.15, 24), ctx.brassMat());
        cap.position.y = 1.92;
        col.add(cap);

        col.position.set(posX, -1.0, 0);
        g.add(col);
        ctx.pillars03.push(col);
      });

      const architrave = new THREE.Mesh(new THREE.BoxGeometry(2.3, 0.16, 0.35), ctx.marbleMat());
      architrave.position.set(0, 1.05, 0);
      g.add(architrave);

      const pediment = new THREE.Mesh(new THREE.ConeGeometry(1.2, 0.5, 4), ctx.brassMat());
      pediment.rotation.y = Math.PI / 4;
      pediment.position.set(0, 1.38, 0);
      g.add(pediment);
      ctx.pediment03 = pediment;
    },
    animate(ctx, t) {
      if (ctx.pediment03) {
        ctx.pediment03.rotation.y = Math.PI / 4 + Math.sin(t * 0.4) * 0.03;
      }
    }
  },

  anim_04: {
    build(ctx, g) {
      ctx.createMuseumPlinth(g, 1.95, 0.16);

      const oceanBase = new THREE.Mesh(
        new THREE.CylinderGeometry(1.88, 1.92, 0.04, 64),
        ctx.graniteMat(0x1e293b)
      );
      oceanBase.position.y = -1.10;
      g.add(oceanBase);

      const argShape = new THREE.Shape();
      argShape.moveTo(-0.25, 1.35);
      argShape.lineTo(0.12, 1.15);
      argShape.lineTo(0.58, 1.05);
      argShape.lineTo(0.42, 0.75);
      argShape.lineTo(0.36, 0.50);
      argShape.lineTo(0.38, 0.35);
      argShape.lineTo(0.60, 0.20);
      argShape.lineTo(0.50, 0.05);
      argShape.lineTo(0.30, -0.10);
      argShape.lineTo(0.36, -0.25);
      argShape.lineTo(0.24, -0.38);
      argShape.lineTo(0.34, -0.52);
      argShape.lineTo(0.18, -0.78);
      argShape.lineTo(0.14, -1.05);
      argShape.lineTo(0.08, -1.30);
      argShape.lineTo(0.05, -1.52);
      argShape.lineTo(-0.02, -1.62);
      argShape.lineTo(-0.08, -1.48);
      argShape.lineTo(-0.14, -1.15);
      argShape.lineTo(-0.28, -0.68);
      argShape.lineTo(-0.38, -0.36);
      argShape.lineTo(-0.40, -0.12);
      argShape.lineTo(-0.42, 0.32);
      argShape.lineTo(-0.38, 0.65);
      argShape.lineTo(-0.34, 1.00);
      argShape.lineTo(-0.30, 1.28);
      argShape.closePath();

      const argGeo = new THREE.ExtrudeGeometry(argShape, {
        depth: 0.08,
        bevelEnabled: true,
        bevelThickness: 0.018,
        bevelSize: 0.016,
        bevelSegments: 3
      });
      const argMesh = new THREE.Mesh(argGeo, ctx.marbleMat(0xf1efe8));
      argMesh.rotation.x = -Math.PI / 2;
      argMesh.position.set(0, -1.08, 0);
      g.add(argMesh);

      const argEdges = new THREE.LineSegments(
        new THREE.EdgesGeometry(argGeo, 28),
        new THREE.LineBasicMaterial({ color: 0xb8860b, transparent: true, opacity: 0.45 })
      );
      argMesh.add(argEdges);

      const shelfShape = new THREE.Shape();
      shelfShape.moveTo(0.38, 0.35);
      shelfShape.lineTo(0.72, 0.18);
      shelfShape.lineTo(0.68, -0.15);
      shelfShape.lineTo(0.62, -0.45);
      shelfShape.lineTo(0.66, -0.85);
      shelfShape.lineTo(0.70, -1.12);
      shelfShape.lineTo(0.64, -1.34);
      shelfShape.lineTo(0.25, -1.45);
      shelfShape.lineTo(0.05, -1.52);
      shelfShape.lineTo(0.08, -1.30);
      shelfShape.lineTo(0.14, -1.05);
      shelfShape.lineTo(0.18, -0.78);
      shelfShape.lineTo(0.34, -0.52);
      shelfShape.lineTo(0.24, -0.38);
      shelfShape.lineTo(0.36, -0.25);
      shelfShape.lineTo(0.30, -0.10);
      shelfShape.lineTo(0.50, 0.05);
      shelfShape.lineTo(0.60, 0.20);
      shelfShape.closePath();

      const shelfGeo = new THREE.ExtrudeGeometry(shelfShape, {
        depth: 0.025,
        bevelEnabled: true,
        bevelThickness: 0.008,
        bevelSize: 0.008,
        bevelSegments: 2
      });
      const shelfMat = new THREE.MeshStandardMaterial({
        color: 0x0284c7,
        roughness: 0.32,
        metalness: 0.15,
        transparent: true,
        opacity: 0.35
      });
      const shelfMesh = new THREE.Mesh(shelfGeo, shelfMat);
      shelfMesh.rotation.x = -Math.PI / 2;
      shelfMesh.position.set(0, -1.096, 0);
      g.add(shelfMesh);

      const shelfEdges = new THREE.LineSegments(
        new THREE.EdgesGeometry(shelfGeo, 24),
        new THREE.LineBasicMaterial({ color: 0x38bdf8, transparent: true, opacity: 0.65 })
      );
      shelfMesh.add(shelfEdges);

      const gmShape = new THREE.Shape();
      gmShape.moveTo(0.39, -1.15);
      gmShape.lineTo(0.43, -1.13);
      gmShape.lineTo(0.46, -1.16);
      gmShape.lineTo(0.47, -1.21);
      gmShape.lineTo(0.44, -1.26);
      gmShape.lineTo(0.40, -1.25);
      gmShape.lineTo(0.38, -1.20);
      gmShape.closePath();

      const isShape = new THREE.Shape();
      isShape.moveTo(0.49, -1.13);
      isShape.lineTo(0.56, -1.12);
      isShape.lineTo(0.59, -1.16);
      isShape.lineTo(0.54, -1.20);
      isShape.lineTo(0.57, -1.25);
      isShape.lineTo(0.53, -1.28);
      isShape.lineTo(0.49, -1.24);
      isShape.lineTo(0.51, -1.18);
      isShape.closePath();

      const ieShape = new THREE.Shape();
      ieShape.moveTo(0.12, -1.53);
      ieShape.lineTo(0.19, -1.51);
      ieShape.lineTo(0.22, -1.54);
      ieShape.lineTo(0.14, -1.56);
      ieShape.closePath();

      const malvinasExtrudeOpts = {
        depth: 0.075,
        bevelEnabled: true,
        bevelThickness: 0.016,
        bevelSize: 0.014,
        bevelSegments: 3
      };

      const gmGeo = new THREE.ExtrudeGeometry(gmShape, malvinasExtrudeOpts);
      const isGeo = new THREE.ExtrudeGeometry(isShape, malvinasExtrudeOpts);
      const ieGeo = new THREE.ExtrudeGeometry(ieShape, {
        depth: 0.06,
        bevelEnabled: true,
        bevelThickness: 0.01,
        bevelSize: 0.01
      });

      const gmMesh = new THREE.Mesh(gmGeo, ctx.marbleMat(0xfdfbf7));
      const isMesh = new THREE.Mesh(isGeo, ctx.marbleMat(0xfdfbf7));
      const ieMesh = new THREE.Mesh(ieGeo, ctx.marbleMat(0xfdfbf7));

      [gmMesh, isMesh, ieMesh].forEach((m) => {
        m.rotation.x = -Math.PI / 2;
        m.position.set(0, -1.08, 0);
      });

      gmMesh.add(new THREE.LineSegments(
        new THREE.EdgesGeometry(gmGeo, 20),
        new THREE.LineBasicMaterial({ color: 0xd4af37, linewidth: 2 })
      ));
      isMesh.add(new THREE.LineSegments(
        new THREE.EdgesGeometry(isGeo, 20),
        new THREE.LineBasicMaterial({ color: 0xd4af37, linewidth: 2 })
      ));

      g.add(gmMesh, isMesh, ieMesh);

      const paBeacon = new THREE.Group();
      const paPin = new THREE.Mesh(new THREE.CylinderGeometry(0.007, 0.010, 0.05, 12), ctx.brassMat(0xd4af37));
      paPin.position.set(0.575, -0.98, 1.15);
      paBeacon.add(paPin);

      const paGem = new THREE.Mesh(
        new THREE.SphereGeometry(0.018, 16, 16),
        ctx.glassMat(0x38bdf8, { roughness: 0.1, transmission: 0.9 })
      );
      paGem.position.set(0.575, -0.945, 1.15);
      paBeacon.add(paGem);

      const paHalo = new THREE.Mesh(new THREE.TorusGeometry(0.024, 0.0025, 8, 16), ctx.brassMat());
      paHalo.rotation.x = Math.PI / 2;
      paHalo.position.set(0.575, -0.945, 1.15);
      paBeacon.add(paHalo);

      const paLight = new THREE.PointLight(0x38bdf8, 0.8, 0.9);
      paLight.position.set(0.575, -0.94, 1.15);
      paBeacon.add(paLight);
      g.add(paBeacon);

      const malvinasLabel = ctx.createLabelSprite(
        "ISLAS MALVINAS",
        "Soberanía Argentina • Atlántico Sur",
        "#0f2d59",
        true,
        { x: 0.65, y: 0.18 }
      );
      malvinasLabel.position.set(0.68, -0.72, 1.22);
      g.add(malvinasLabel);

      const malvinasLeaderGeo = new THREE.BufferGeometry().setFromPoints([
        new THREE.Vector3(0.575, -0.94, 1.15),
        new THREE.Vector3(0.68, -0.78, 1.22)
      ]);
      g.add(new THREE.Line(
        malvinasLeaderGeo,
        new THREE.LineBasicMaterial({ color: 0xb8860b, transparent: true, opacity: 0.65 })
      ));

      const marArgLabel = ctx.createLabelSprite(
        "MAR ARGENTINO",
        "Océano Atlántico Sur • Plataforma Continental",
        "#0284c7",
        false,
        { x: 0.70, y: 0.17 }
      );
      marArgLabel.position.set(0.72, -0.90, 0.68);
      g.add(marArgLabel);

      const oceanRim = new THREE.Mesh(
        new THREE.TorusGeometry(1.90, 0.012, 16, 64),
        ctx.brassMat(0xd4af37)
      );
      oceanRim.rotation.x = Math.PI / 2;
      oceanRim.position.y = -1.09;
      g.add(oceanRim);

      const rnShape = new THREE.Shape();
      rnShape.moveTo(-0.26, -0.12);
      rnShape.lineTo(0.08, -0.14);
      rnShape.lineTo(0.28, -0.18);
      rnShape.lineTo(0.36, -0.25);
      rnShape.lineTo(0.25, -0.33);
      rnShape.lineTo(0.23, -0.42);
      rnShape.lineTo(-0.36, -0.42);
      rnShape.lineTo(-0.38, -0.38);
      rnShape.lineTo(-0.34, -0.28);
      rnShape.lineTo(-0.24, -0.19);
      rnShape.closePath();

      const rnGeo = new THREE.ExtrudeGeometry(rnShape, {
        depth: 0.12,
        bevelEnabled: true,
        bevelThickness: 0.02,
        bevelSize: 0.015,
        bevelSegments: 3
      });
      const rnMesh = new THREE.Mesh(rnGeo, ctx.brassMat(0xd4af37));
      rnMesh.rotation.x = -Math.PI / 2;
      rnMesh.position.set(0, -1.00, 0);
      g.add(rnMesh);

      rnMesh.add(new THREE.LineSegments(
        new THREE.EdgesGeometry(rnGeo, 20),
        new THREE.LineBasicMaterial({ color: 0xffe082, linewidth: 2 })
      ));

      const riverCurve = new THREE.CatmullRomCurve3([
        new THREE.Vector3(-0.24, -0.87, 0.19),
        new THREE.Vector3(-0.06, -0.87, 0.20),
        new THREE.Vector3(0.12, -0.87, 0.22),
        new THREE.Vector3(0.26, -0.87, 0.24),
        new THREE.Vector3(0.36, -0.87, 0.25)
      ]);
      g.add(new THREE.Mesh(new THREE.TubeGeometry(riverCurve, 24, 0.01, 6, false), ctx.glassMat(0x0284c7)));

      const routeCurve = new THREE.CatmullRomCurve3([
        new THREE.Vector3(0.36, -0.872, 0.25),
        new THREE.Vector3(0.14, -0.872, 0.31),
        new THREE.Vector3(0.00, -0.872, 0.32),
        new THREE.Vector3(-0.14, -0.872, 0.33),
        new THREE.Vector3(-0.34, -0.872, 0.28)
      ]);
      g.add(new THREE.Mesh(new THREE.TubeGeometry(routeCurve, 32, 0.007, 6, false), ctx.brassMat(0xb8860b)));

      const sedesData = [
        {
          nombre: "VIEDMA",
          tipo: "★ SEDE CENTRAL",
          x: 0.36, z: 0.25,
          isCabecera: true,
          colorGem: 0xffd700,
          labelPos: { x: 0.44, y: -0.36, z: 0.14 }
        },
        {
          nombre: "Nodo Valcheta",
          tipo: "Portal Línea Sur",
          x: 0.14, z: 0.31,
          isCabecera: false,
          colorGem: 0x0284c7,
          labelPos: { x: 0.14, y: -0.46, z: 0.15 }
        },
        {
          nombre: "Nodo Ramos Mexía",
          tipo: "Línea Sur Alta",
          x: 0.00, z: 0.32,
          isCabecera: false,
          colorGem: 0x38bdf8,
          labelPos: { x: -0.02, y: -0.62, z: 0.48 }
        },
        {
          nombre: "Nodo Los Menucos",
          tipo: "Sur Central",
          x: -0.14, z: 0.33,
          isCabecera: false,
          colorGem: 0x10b981,
          labelPos: { x: -0.28, y: -0.44, z: 0.20 }
        },
        {
          nombre: "Nodo Sierra Grande",
          tipo: "Costa Atlántica",
          x: 0.23, z: 0.41,
          isCabecera: false,
          colorGem: 0xf59e0b,
          labelPos: { x: 0.35, y: -0.58, z: 0.52 }
        }
      ];

      const viedmaBeaconPos = new THREE.Vector3(0.36, -0.58, 0.25);
      ctx.nodeCurves04 = [];
      ctx.nodePulses04 = [];

      sedesData.forEach((sede) => {
        const pinGroup = new THREE.Group();

        if (sede.isCabecera) {
          const step1 = new THREE.Mesh(new THREE.CylinderGeometry(0.07, 0.09, 0.022, 24), ctx.brassMat());
          step1.position.y = -0.865;
          pinGroup.add(step1);

          const step2 = new THREE.Mesh(new THREE.CylinderGeometry(0.05, 0.055, 0.016, 24), ctx.marbleMat());
          step2.position.y = -0.846;
          pinGroup.add(step2);

          const stela = new THREE.Mesh(new THREE.CylinderGeometry(0.022, 0.026, 0.24, 20), ctx.marbleMat(0xfdfbf7));
          stela.position.y = -0.72;
          pinGroup.add(stela);

          const collar = new THREE.Mesh(new THREE.TorusGeometry(0.029, 0.0035, 12, 24), ctx.brassMat());
          collar.rotation.x = Math.PI / 2;
          collar.position.y = -0.61;
          pinGroup.add(collar);

          const orb = new THREE.Mesh(new THREE.SphereGeometry(0.042, 24, 24), ctx.brassMat(0xffd700));
          orb.position.y = -0.58;
          pinGroup.add(orb);

          const armRing = new THREE.Group();
          const r1 = new THREE.Mesh(new THREE.TorusGeometry(0.075, 0.005, 16, 36), ctx.brassMat());
          const r2 = new THREE.Mesh(new THREE.TorusGeometry(0.075, 0.005, 16, 36), ctx.brassMat());
          r2.rotation.x = Math.PI / 2;
          armRing.add(r1, r2);
          armRing.position.y = -0.58;
          pinGroup.add(armRing);
          ctx.viedmaRing04 = armRing;

          const beaconLight = new THREE.PointLight(0xffd700, 1.4, 2.2);
          beaconLight.position.y = -0.56;
          pinGroup.add(beaconLight);
        } else {
          const base = new THREE.Mesh(new THREE.CylinderGeometry(0.038, 0.046, 0.016, 20), ctx.brassMat(0xd4af37));
          base.position.y = -0.87;
          pinGroup.add(base);

          const mast = new THREE.Mesh(new THREE.CylinderGeometry(0.006, 0.006, 0.14, 12), ctx.brassMat());
          mast.position.y = -0.79;
          pinGroup.add(mast);

          const gem = new THREE.Mesh(
            new THREE.SphereGeometry(0.026, 20, 20),
            ctx.glassMat(sede.colorGem, { roughness: 0.08, transmission: 0.85 })
          );
          gem.position.y = -0.71;
          pinGroup.add(gem);

          const ring = new THREE.Mesh(new THREE.TorusGeometry(0.036, 0.0035, 12, 24), ctx.brassMat());
          ring.rotation.x = Math.PI / 2;
          ring.position.y = -0.71;
          pinGroup.add(ring);

          const nodeLight = new THREE.PointLight(sede.colorGem, 0.7, 1.2);
          nodeLight.position.y = -0.70;
          pinGroup.add(nodeLight);

          const nodeTarget = new THREE.Vector3(sede.x, -0.71, sede.z);
          const dist = viedmaBeaconPos.distanceTo(nodeTarget);
          const midPoint = new THREE.Vector3().addVectors(viedmaBeaconPos, nodeTarget).multiplyScalar(0.5);
          midPoint.y = -0.58 + dist * 0.72;

          const arcCurve = new THREE.QuadraticBezierCurve3(viedmaBeaconPos, midPoint, nodeTarget);
          const arcMesh = new THREE.Mesh(
            new THREE.TubeGeometry(arcCurve, 36, 0.0042, 8, false),
            new THREE.MeshStandardMaterial({
              color: 0xe6b800,
              roughness: 0.15,
              metalness: 0.85,
              emissive: 0x996515,
              emissiveIntensity: 0.25
            })
          );
          g.add(arcMesh);

          const pulse = new THREE.Mesh(
            new THREE.SphereGeometry(0.014, 16, 16),
            new THREE.MeshBasicMaterial({ color: 0xfffad0 })
          );
          pulse.position.copy(nodeTarget);
          g.add(pulse);

          ctx.nodeCurves04.push(arcCurve);
          ctx.nodePulses04.push(pulse);
        }

        pinGroup.position.set(sede.x, 0, sede.z);
        g.add(pinGroup);

        const label = ctx.createLabelSprite(
          sede.nombre,
          sede.tipo,
          sede.isCabecera ? "#996515" : "#0f2d59",
          sede.isCabecera,
          sede.isCabecera ? { x: 0.65, y: 0.20 } : { x: 0.48, y: 0.15 }
        );
        label.position.set(sede.labelPos.x, sede.labelPos.y, sede.labelPos.z);
        g.add(label);

        const pinTop = new THREE.Vector3(sede.x, sede.isCabecera ? -0.54 : -0.68, sede.z);
        const labelAnchor = new THREE.Vector3(sede.labelPos.x, sede.labelPos.y - 0.06, sede.labelPos.z);
        g.add(new THREE.Line(
          new THREE.BufferGeometry().setFromPoints([pinTop, labelAnchor]),
          new THREE.LineBasicMaterial({ color: 0xb8860b, transparent: true, opacity: 0.55 })
        ));
      });

      const compassGroup = new THREE.Group();
      compassGroup.position.set(0.78, -1.07, 0.28);

      const compRing = new THREE.Mesh(new THREE.RingGeometry(0.16, 0.19, 32), ctx.brassMat());
      compRing.rotation.x = -Math.PI / 2;
      compassGroup.add(compRing);

      const starGeom = new THREE.ConeGeometry(0.05, 0.22, 4);
      const needleN = new THREE.Mesh(starGeom, ctx.brassMat(0xd4af37));
      needleN.rotation.x = Math.PI / 2;
      compassGroup.add(needleN);
      ctx.compassNeedle04 = needleN;

      const needleS = new THREE.Mesh(starGeom, ctx.graniteMat());
      needleS.rotation.x = -Math.PI / 2;
      compassGroup.add(needleS);
      g.add(compassGroup);

      const cartela = ctx.createLabelSprite(
        "RED DE NODOS CURZAS",
        "Res. CD-CURZA N° 196/2022 • Docencia Híbrida",
        "#0f2d59",
        false,
        { x: 0.62, y: 0.18 }
      );
      cartela.position.set(0.10, -1.02, 1.68);
      g.add(cartela);
    },
    animate(ctx, t) {
      if (ctx.viedmaRing04) {
        ctx.viedmaRing04.rotation.y = t * 0.45;
        ctx.viedmaRing04.rotation.x = Math.sin(t * 0.3) * 0.2;
      }
      if (ctx.nodePulses04 && ctx.nodeCurves04) {
        ctx.nodePulses04.forEach((pulse, idx) => {
          const curve = ctx.nodeCurves04[idx];
          if (curve) {
            const prog = (t * 0.35 + idx * 0.25) % 1.0;
            pulse.position.copy(curve.getPoint(prog));
          }
        });
      }
      if (ctx.compassNeedle04) {
        ctx.compassNeedle04.rotation.z = Math.sin(t * 0.5) * 0.04;
      }
      const g4 = ctx.scenes["anim_04"];
      if (g4) {
        g4.rotation.y = ctx.userRotation.y + Math.sin(t * 0.12) * 0.04;
        g4.rotation.x = ctx.userRotation.x;
      }
    }
  }
});
