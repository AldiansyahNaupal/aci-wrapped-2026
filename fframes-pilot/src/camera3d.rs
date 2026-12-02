use fframes::Svgr;

#[derive(Clone, Copy, Debug)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    pub fn lerp(self, o: Self, t: f32) -> Self {
        Self::new(
            self.x + (o.x - self.x) * t,
            self.y + (o.y - self.y) * t,
            self.z + (o.z - self.z) * t,
        )
    }

    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn normalized(self) -> Self {
        let l = self.len().max(1e-6);
        self.scale(1.0 / l)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Camera3D {
    pub pos: Vec3,
    pub target: Vec3,
    pub fov_deg: f32,
    pub roll_rad: f32,
    forward: Vec3,
    right: Vec3,
    up: Vec3,
    focal_px: f32,
}

impl Camera3D {
    pub fn new(pos: Vec3, target: Vec3, fov_deg: f32, roll_rad: f32) -> Self {
        let forward = target.sub(pos).normalized();
        let world_up = Vec3::new(0.0, 1.0, 0.0);
        let base_right = forward.cross(world_up).normalized();
        let base_up = base_right.cross(forward).normalized();

        let (sr, cr) = roll_rad.sin_cos();
        let right = base_right.scale(cr).add(base_up.scale(sr));
        let up = base_up.scale(cr).sub(base_right.scale(sr));
        let focal_px = 540.0 / (fov_deg.to_radians() * 0.5).tan();

        Self {
            pos,
            target,
            fov_deg,
            roll_rad,
            forward,
            right,
            up,
            focal_px,
        }
    }

    /// Returns (screen_x, screen_y, cam_depth). Rejects points behind near plane.
    pub fn project(&self, p: Vec3) -> Option<(f32, f32, f32)> {
        let d = p.sub(self.pos);
        let cz = d.dot(self.forward);
        if cz <= 0.35 {
            return None;
        }
        let cx = d.dot(self.right);
        let cy = d.dot(self.up);
        let sx = 960.0 + (cx / cz) * self.focal_px;
        let sy = 540.0 - (cy / cz) * self.focal_px;
        Some((sx, sy, cz))
    }

    pub fn pixel_scale_at(&self, p: Vec3) -> Option<f32> {
        let (_, _, cz) = self.project(p)?;
        Some(self.focal_px / cz)
    }
}

fn ease_in_out_quint(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    if u < 0.5 {
        16.0 * u * u * u * u * u
    } else {
        1.0 - (-2.0 * u + 2.0).powi(5) / 2.0
    }
}

/// Returns (Camera3D, stage_f in 0.0..=3.0, transit_speed in 0.0..=1.0).
pub fn camera_at(t: f32) -> (Camera3D, f32, f32) {
    // 4 station hero poses
    let p0 = Vec3::new(-0.35 + (t * 0.55).sin() * 0.38, 2.35 + (t * 0.4).cos() * 0.12, 11.2);
    let t0 = Vec3::new(0.45, 2.10, 0.0);

    let p1 = Vec3::new(26.0 + ((t - 4.0) * 0.55).sin() * 0.42, 3.85 + ((t - 4.0) * 0.45).cos() * 0.14, 11.6);
    let t1 = Vec3::new(26.2, 1.40, 0.0);

    let p2 = Vec3::new(52.0 + ((t - 8.0) * 0.50).sin() * 0.45, 3.50 + ((t - 8.0) * 0.4).cos() * 0.12, 12.4);
    let t2 = Vec3::new(52.1, 2.05, 0.0);

    let p3 = Vec3::new(78.0 + ((t - 12.0) * 0.45).sin() * 0.28, 2.35 + ((t - 12.0) * 0.35).cos() * 0.10, 10.6 - ((t - 12.0).clamp(0.0, 4.0) * 0.10));
    let t3 = Vec3::new(78.0, 2.20, 0.0);

    // Transit windows: 3.50..4.35, 7.50..8.35, 11.50..12.35
    let (pos, target, stage_f, speed, roll) = if t < 3.50 {
        (p0, t0, 0.0, 0.0, 0.0)
    } else if t < 4.35 {
        let u = (t - 3.50) / 0.85;
        let e = ease_in_out_quint(u);
        let arc_y = (u * std::f32::consts::PI).sin() * 1.4;
        let arc_z = (u * std::f32::consts::PI).sin() * 2.2;
        let pos = p0.lerp(p1, e).add(Vec3::new(0.0, arc_y, arc_z));
        let tgt = t0.lerp(t1, e);
        let spd = (u * std::f32::consts::PI).sin();
        (pos, tgt, e, spd, -0.065 * spd)
    } else if t < 7.50 {
        (p1, t1, 1.0, 0.0, 0.0)
    } else if t < 8.35 {
        let u = (t - 7.50) / 0.85;
        let e = ease_in_out_quint(u);
        let arc_y = (u * std::f32::consts::PI).sin() * 1.6;
        let arc_z = (u * std::f32::consts::PI).sin() * 2.5;
        let pos = p1.lerp(p2, e).add(Vec3::new(0.0, arc_y, arc_z));
        let tgt = t1.lerp(t2, e);
        let spd = (u * std::f32::consts::PI).sin();
        (pos, tgt, 1.0 + e, spd, 0.065 * spd)
    } else if t < 11.50 {
        (p2, t2, 2.0, 0.0, 0.0)
    } else if t < 12.35 {
        let u = (t - 11.50) / 0.85;
        let e = ease_in_out_quint(u);
        let arc_y = (u * std::f32::consts::PI).sin() * 1.2;
        let arc_z = (u * std::f32::consts::PI).sin() * 2.0;
        let pos = p2.lerp(p3, e).add(Vec3::new(0.0, arc_y, arc_z));
        let tgt = t2.lerp(t3, e);
        let spd = (u * std::f32::consts::PI).sin();
        (pos, tgt, 2.0 + e, spd, -0.055 * spd)
    } else {
        (p3, t3, 3.0, 0.0, 0.0)
    };

    let fov = 42.0 + speed * 5.0;
    (Camera3D::new(pos, target, fov, roll), stage_f, speed)
}

pub fn pts_str(pts: &[(f32, f32)]) -> String {
    let mut s = String::with_capacity(pts.len() * 14);
    for (i, &(x, y)) in pts.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        use std::fmt::Write;
        let _ = write!(s, "{x:.1},{y:.1}");
    }
    s
}

/// Depth-sorted 3D prism with lit top, front, and side faces.
pub fn project_prism<'a>(
    cam: &Camera3D,
    center_x: f32,
    base_y: f32,
    center_z: f32,
    w: f32,
    h: f32,
    d: f32,
    top_col: &'a str,
    front_col: &'a str,
    side_col: &'a str,
    edge_col: &'a str,
    opacity: f32,
) -> Option<(f32, Svgr<'a>)> {
    if h <= 0.02 || opacity <= 0.01 {
        return None;
    }
    let hw = w * 0.5;
    let hd = d * 0.5;
    let y0 = base_y;
    let y1 = base_y + h;

    let v = [
        Vec3::new(center_x - hw, y0, center_z - hd), // 0: L B Back
        Vec3::new(center_x + hw, y0, center_z - hd), // 1: R B Back
        Vec3::new(center_x + hw, y0, center_z + hd), // 2: R B Front
        Vec3::new(center_x - hw, y0, center_z + hd), // 3: L B Front
        Vec3::new(center_x - hw, y1, center_z - hd), // 4: L T Back
        Vec3::new(center_x + hw, y1, center_z - hd), // 5: R T Back
        Vec3::new(center_x + hw, y1, center_z + hd), // 6: R T Front
        Vec3::new(center_x - hw, y1, center_z + hd), // 7: L T Front
    ];

    let mut p = [(0.0_f32, 0.0_f32); 8];
    let mut depth_sum = 0.0_f32;
    for i in 0..8 {
        let (sx, sy, cz) = cam.project(v[i])?;
        p[i] = (sx, sy);
        depth_sum += cz;
    }

    let mut faces: Vec<(f32, Svgr<'a>)> = Vec::with_capacity(4);

    // Front face (3, 2, 6, 7)
    let f_pts = pts_str(&[p[3], p[2], p[6], p[7]]);
    let f_depth = (v[3].z + v[2].z) * 0.5;
    faces.push((
        cam.pos.z - f_depth,
        fframes::svgr!(<polygon points={f_pts} fill={front_col} fill-opacity={opacity} stroke={edge_col} stroke-width="1.5" stroke-opacity={opacity * 0.65} stroke-linejoin="round" />),
    ));

    // Side face depending on camera X relative to center_x
    if cam.pos.x >= center_x {
        let s_pts = pts_str(&[p[2], p[1], p[5], p[6]]);
        faces.push((
            cam.pos.sub(Vec3::new(center_x + hw, y0 + h * 0.5, center_z)).len(),
            fframes::svgr!(<polygon points={s_pts} fill={side_col} fill-opacity={opacity} stroke={edge_col} stroke-width="1.5" stroke-opacity={opacity * 0.65} stroke-linejoin="round" />),
        ));
    } else {
        let s_pts = pts_str(&[p[0], p[3], p[7], p[4]]);
        faces.push((
            cam.pos.sub(Vec3::new(center_x - hw, y0 + h * 0.5, center_z)).len(),
            fframes::svgr!(<polygon points={s_pts} fill={side_col} fill-opacity={opacity} stroke={edge_col} stroke-width="1.5" stroke-opacity={opacity * 0.65} stroke-linejoin="round" />),
        ));
    }

    // Top face (4, 5, 6, 7) if camera is above y1
    if cam.pos.y >= y1 - 0.1 {
        let t_pts = pts_str(&[p[4], p[5], p[6], p[7]]);
        faces.push((
            cam.pos.sub(Vec3::new(center_x, y1, center_z)).len(),
            fframes::svgr!(<polygon points={t_pts} fill={top_col} fill-opacity={opacity} stroke={edge_col} stroke-width="1.8" stroke-opacity={opacity * 0.85} stroke-linejoin="round" />),
        ));
    }

    faces.sort_by(|a, b| b.0.total_cmp(&a.0));
    let out: Vec<Svgr<'a>> = faces.into_iter().map(|(_, g)| g).collect();
    Some((depth_sum / 8.0, fframes::svgr!(<g>{out}</g>)))
}

/// Perspective 3D floor grid for grounding stations in space.
pub fn project_floor_grid<'a>(
    cam: &Camera3D,
    center_x: f32,
    line_col: &'a str,
    beat_pulse: f32,
    alpha: f32,
) -> Svgr<'a> {
    if alpha <= 0.01 {
        return Svgr::empty();
    }
    let mut lines = Vec::new();
    let op = (0.14 + 0.08 * beat_pulse) * alpha;
    // Lines along Z
    for ix in -6..=6 {
        let x = center_x + ix as f32 * 1.4;
        if let (Some((x0, y0, _)), Some((x1, y1, _))) = (
            cam.project(Vec3::new(x, 0.0, -4.5)),
            cam.project(Vec3::new(x, 0.0, 4.5)),
        ) {
            lines.push(fframes::svgr!(
                <line x1={x0} y1={y0} x2={x1} y2={y1} stroke={line_col} stroke-width="1.3" stroke-opacity={op} />
            ));
        }
    }
    // Lines along X
    for iz in -3..=3 {
        let z = iz as f32 * 1.4;
        if let (Some((x0, y0, _)), Some((x1, y1, _))) = (
            cam.project(Vec3::new(center_x - 8.4, 0.0, z)),
            cam.project(Vec3::new(center_x + 8.4, 0.0, z)),
        ) {
            lines.push(fframes::svgr!(
                <line x1={x0} y1={y0} x2={x1} y2={y1} stroke={line_col} stroke-width="1.3" stroke-opacity={op} />
            ));
        }
    }
    fframes::svgr!(<g>{lines}</g>)
}
