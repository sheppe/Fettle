// SPDX-License-Identifier: MIT
use fettle_geom::{Mat4, Vec3};
use fettle_ops::primitives;
use fettle_ops::transforms::{
    snap_centre_delta, snap_grid_delta, snap_grid_value, snap_vertex_delta, transformed_mesh,
};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn transform_compose_inverse_round_trip(
        t in prop::array::uniform3(-100.0f64..100.0),
        angles in prop::array::uniform3(-180.0f64..180.0),
        s in prop::array::uniform3(0.05f64..10.0),
        p in prop::array::uniform3(-50.0f64..50.0),
    ) {
        let p = Vec3::new(p[0], p[1], p[2]);
        let m = Mat4::compose_trs(Vec3::new(t[0], t[1], t[2]), angles, Vec3::new(s[0], s[1], s[2]));
        let inv = m.inverse().expect("compose_trs is invertible");
        let q = m.transform_point(p);
        let back = inv.transform_point(q);
        prop_assert!(back.approx_eq(p, 1e-8), "p={p:?} back={back:?}");
        let ident = m.mul(&inv);
        prop_assert!(ident.approx_eq(&Mat4::IDENTITY, 1e-8), "ident={ident:?}");
        let ident2 = inv.mul(&m);
        prop_assert!(ident2.approx_eq(&Mat4::IDENTITY, 1e-8));
        let det = m.determinant3();
        let want = s[0] * s[1] * s[2];
        prop_assert!((det - want).abs() <= 1e-8 * want.abs().max(1.0));
    }

    #[test]
    fn scale_volume_factor_is_det(
        s in prop::array::uniform3(0.1f64..5.0),
        t in (-20.0f64..20.0),
    ) {
        let m = primitives::box_mesh([10.0, 20.0, 30.0]).unwrap();
        let mat = Mat4::translation(Vec3::new(t, -t * 0.5, t * 0.25))
            .mul(&Mat4::scale(Vec3::new(s[0], s[1], s[2])));
        let out = transformed_mesh(&m, &mat);
        let ratio = out.signed_volume() / m.signed_volume();
        let want = s[0] * s[1] * s[2];
        prop_assert!((ratio - want).abs() <= 1e-9 * want.abs().max(1.0), "ratio {ratio} want {want}");
    }

    #[test]
    fn grid_snap_is_idempotent_and_lands_exactly(
        step in 0.01f64..50.0,
        k in -1000i64..1000,
        frac in -0.49f64..0.49,
    ) {
        let target = k as f64 * step;
        let snapped = snap_grid_value(target, step);
        prop_assert!((snapped - target).abs() <= 1e-9 * step.abs().max(1.0));
        let again = snap_grid_value(snapped, step);
        prop_assert_eq!(again.to_bits(), snapped.to_bits(), "idempotent");
        // a value within half a step lands exactly on the grid target
        let near = target + frac * step;
        let hit = snap_grid_value(near, step);
        prop_assert!((hit - target).abs() <= 1e-9 * step.abs().max(1.0), "near={near} hit={hit} target={target}");
        let d = snap_grid_delta(Vec3::new(near, -near, near * 0.5), step);
        let snapped_origin = Vec3::new(near, -near, near * 0.5) + d;
        let d2 = snap_grid_delta(snapped_origin, step);
        prop_assert!(d2.length() <= 1e-9);
    }

    #[test]
    fn vertex_and_centre_snaps_land_exactly_and_are_idempotent(
        a_min in prop::array::uniform3(-100.0f64..100.0),
        a_size in prop::array::uniform3(1.0f64..50.0),
        b_min in prop::array::uniform3(-100.0f64..100.0),
        b_size in prop::array::uniform3(1.0f64..50.0),
    ) {
        let a = fettle_geom::Aabb {
            min: Vec3::new(a_min[0], a_min[1], a_min[2]),
            max: Vec3::new(a_min[0] + a_size[0], a_min[1] + a_size[1], a_min[2] + a_size[2]),
        };
        let b = fettle_geom::Aabb {
            min: Vec3::new(b_min[0], b_min[1], b_min[2]),
            max: Vec3::new(b_min[0] + b_size[0], b_min[1] + b_size[1], b_min[2] + b_size[2]),
        };
        let dv = snap_vertex_delta(&a, &b);
        let moved_v = fettle_geom::Aabb { min: a.min + dv, max: a.max + dv };
        prop_assert!(moved_v.min.approx_eq(b.min, 1e-9));
        prop_assert!(snap_vertex_delta(&moved_v, &b).length() <= 1e-9);

        let dc = snap_centre_delta(&a, &b);
        let moved_c = fettle_geom::Aabb { min: a.min + dc, max: a.max + dc };
        prop_assert!(moved_c.center().approx_eq(b.center(), 1e-9));
        prop_assert!(snap_centre_delta(&moved_c, &b).length() <= 1e-9);
    }
}
