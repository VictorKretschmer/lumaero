//! Pincel: tudo o que aparece na barra e desenhado aqui, em pixels logicos.
use crate::{tema::{Cor, Tema}, win::Superficie};
use std::cell::RefCell;
use windows::{
    core::{w, Interface, Result},
    Win32::{Foundation::RECT, Graphics::{Direct2D::{Common::*, *}, DirectWrite::*, Dxgi::Common::*}},
};
use windows_numerics::{Matrix3x2, Vector2};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Ret { pub x: f32, pub y: f32, pub w: f32, pub a: f32 }
impl Ret {
    pub fn novo(x: f32, y: f32, w: f32, a: f32) -> Ret { Ret { x, y, w, a } }
    pub fn dir(&self) -> f32 { self.x + self.w }
    pub fn base(&self) -> f32 { self.y + self.a }
    pub fn tem(&self, x: f32, y: f32) -> bool { x >= self.x && x < self.dir() && y >= self.y && y < self.base() }
    fn d2(&self) -> D2D_RECT_F { D2D_RECT_F { left: self.x, top: self.y, right: self.dir(), bottom: self.base() } }
}
fn cf(c: Cor) -> D2D1_COLOR_F { D2D1_COLOR_F { r: c.r, g: c.g, b: c.b, a: c.a } }
fn v(x: f32, y: f32) -> Vector2 { Vector2 { X: x, Y: y } }

pub struct Pincel { fab: ID2D1Factory, dc: ID2D1DCRenderTarget, alvo: RefCell<ID2D1RenderTarget>, pub sup: Superficie, hora: IDWriteTextFormat, data: IDWriteTextFormat, nome: IDWriteTextFormat, titulo: IDWriteTextFormat, simb: IDWriteTextFormat, escreve: IDWriteFactory }

impl Pincel {
    /// Desenha por processador de proposito: a faixa e pequena, e carregar o driver de video custaria dezenas de MB.
    pub fn novo(w: i32, a: i32, escala: f32) -> Result<Pincel> {
        unsafe {
            let fab: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let rt = fab.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE, pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96. * escala, dpiY: 96. * escala, ..Default::default()
            })?;
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let escreve: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let fmt = |peso, t, centro: bool| -> Result<IDWriteTextFormat> {
                let f = escreve.CreateTextFormat(w!("Segoe UI"), None, peso, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, t, w!("pt-br"))?; f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                if centro { f.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)? }
                else { f.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &escreve.CreateEllipsisTrimmingSign(&f)?)? }
                f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?; Ok(f)
            };
            let (hora, data, nome, titulo) = (fmt(DWRITE_FONT_WEIGHT_SEMI_BOLD, 11.5, true)?, fmt(DWRITE_FONT_WEIGHT_NORMAL, 9.5, true)?, fmt(DWRITE_FONT_WEIGHT_SEMI_BOLD, 12., true)?, fmt(DWRITE_FONT_WEIGHT_NORMAL, 11.5, false)?);
            let simb = escreve.CreateTextFormat(w!("Segoe Fluent Icons"), None, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, 14., w!("pt-br"))?; simb.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?; simb.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            Ok(Pincel { simb, fab, alvo: RefCell::new(rt.cast()?), dc: rt, sup: Superficie::nova(w, a)?, hora, data, nome, titulo, escreve })
        }
    }
    pub fn comecar(&self) { unsafe { let r = RECT { left: 0, top: 0, right: self.sup.w, bottom: self.sup.a }; let _ = self.dc.BindDC(self.sup.dc, &r); self.rt().BeginDraw(); self.rt().Clear(Some(&D2D1_COLOR_F::default())); } }
    fn rt(&self) -> ID2D1RenderTarget { self.alvo.borrow().clone() }
    /// Desenha em uma folha separada, para reaproveitar em varios quadros.
    pub fn folha(&self, f: impl FnOnce()) -> Option<ID2D1Bitmap> {
        unsafe { let c = self.dc.CreateCompatibleRenderTarget(None, None, None, D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS_NONE).ok()?; let antes = self.alvo.replace(c.cast().ok()?); c.BeginDraw(); c.Clear(Some(&D2D1_COLOR_F::default())); f(); let r = c.EndDraw(None, None); self.alvo.replace(antes); r.ok()?; c.GetBitmap().ok() }
    }
    pub fn terminar(&self) { unsafe { let _ = self.rt().EndDraw(None, None); } }

    pub fn bitmap(&self, px: &[u8], w: u32, a: u32) -> Option<ID2D1Bitmap> {
        let p = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96., dpiY: 96. };
        unsafe { self.rt().CreateBitmap(D2D_SIZE_U { width: w, height: a }, Some(px.as_ptr() as *const _), w * 4, &p).ok() }
    }
    pub fn imagem(&self, b: &ID2D1Bitmap, r: Ret, alfa: f32) { unsafe { self.rt().DrawBitmap(b, Some(&r.d2()), alfa, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None) } }

    /// Copia so um pedaco da folha, no mesmo lugar.
    pub fn recorte(&self, b: &ID2D1Bitmap, r: Ret) { unsafe { self.rt().DrawBitmap(b, Some(&r.d2()), 1., D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, Some(&r.d2())) } }
    fn cor(&self, c: Cor) -> ID2D1Brush { unsafe { self.rt().CreateSolidColorBrush(&cf(c), None).unwrap().into() } }
    fn paradas(&self, a: Cor, b: Cor) -> ID2D1GradientStopCollection { unsafe { self.rt().CreateGradientStopCollection(&[D2D1_GRADIENT_STOP { position: 0., color: cf(a) }, D2D1_GRADIENT_STOP { position: 1., color: cf(b) }], D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP).unwrap() } }
    fn descida(&self, r: Ret, a: Cor, b: Cor) -> ID2D1Brush { unsafe { self.rt().CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: v(r.x, r.y), endPoint: v(r.x, r.base()) }, None, &self.paradas(a, b)).unwrap().into() } }

    /// Preenche com degrade de cima para baixo; `raio` 0 = cantos retos.
    pub fn cheio(&self, r: Ret, raio: f32, a: Cor, b: Cor) { let p = if a == b { self.cor(a) } else { self.descida(r, a, b) }; unsafe { self.rt().FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r.d2(), radiusX: raio, radiusY: raio }, &p) } }
    pub fn borda(&self, r: Ret, raio: f32, a: Cor, b: Cor, esp: f32) { let p = if a == b { self.cor(a) } else { self.descida(r, a, b) }; unsafe { self.rt().DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r.d2(), radiusX: raio, radiusY: raio }, &p, esp, None) } }
    pub fn linha(&self, x0: f32, y0: f32, x1: f32, y1: f32, c: Cor, esp: f32) { unsafe { self.rt().DrawLine(v(x0, y0), v(x1, y1), &self.cor(c), esp, None) } }
    pub fn elipse(&self, cx: f32, cy: f32, rx: f32, ry: f32, c: Cor, esp: f32) { unsafe { self.rt().DrawEllipse(&D2D1_ELLIPSE { point: v(cx, cy), radiusX: rx, radiusY: ry }, &self.cor(c), esp, None) } }
    /// Mancha de luz que some nas bordas.
    pub fn halo(&self, cx: f32, cy: f32, rx: f32, ry: f32, c: Cor, a: f32) { if a > 0.004 { self.bola(cx, cy, rx, ry, 0., c.com(a), c.com(0.)) } }
    pub fn disco(&self, cx: f32, cy: f32, rx: f32, ry: f32, dentro: Cor, fora: Cor) { self.bola(cx, cy, rx, ry, 0., dentro, fora) }
    /// Desenha girado em volta de um ponto (radianos).
    pub fn girado(&self, g: f32, cx: f32, cy: f32, f: impl FnOnce()) {
        let (s, c) = g.sin_cos(); unsafe { self.rt().SetTransform(&Matrix3x2 { M11: c, M12: s, M21: -s, M22: c, M31: cx - c * cx + s * cy, M32: cy - s * cx - c * cy }); f(); self.rt().SetTransform(&Matrix3x2::identity()) }
    }
    fn bola(&self, cx: f32, cy: f32, rx: f32, ry: f32, foco: f32, dentro: Cor, fora: Cor) {
        unsafe {
            let b = self.rt().CreateRadialGradientBrush(&D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: v(cx, cy), gradientOriginOffset: v(0., foco), radiusX: rx, radiusY: ry }, None, &self.paradas(dentro, fora)).unwrap();
            self.rt().FillEllipse(&D2D1_ELLIPSE { point: v(cx, cy), radiusX: rx, radiusY: ry }, &b)
        }
    }

    /// Desenha so dentro do retangulo arredondado.
    pub fn dentro(&self, r: Ret, raio: f32, f: impl FnOnce()) {
        unsafe {
            if raio <= 0. { self.rt().PushAxisAlignedClip(&r.d2(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE); f(); self.rt().PopAxisAlignedClip(); return; }
            let Ok(g) = self.fab.CreateRoundedRectangleGeometry(&D2D1_ROUNDED_RECT { rect: r.d2(), radiusX: raio, radiusY: raio }) else { return };
            let mut p = D2D1_LAYER_PARAMETERS { contentBounds: r.d2(), geometricMask: std::mem::ManuallyDrop::new(g.cast().ok()), maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, maskTransform: Matrix3x2::identity(), opacity: 1., ..Default::default() };
            self.rt().PushLayer(&p, None); f(); self.rt().PopLayer(); std::mem::ManuallyDrop::drop(&mut p.geometricMask);
        }
    }

    fn escrever(&self, s: &str, f: &IDWriteTextFormat, r: Ret, c: Cor) { let t: Vec<u16> = s.encode_utf16().collect(); unsafe { self.rt().DrawText(&t, f, &r.d2(), &self.cor(c), D2D1_DRAW_TEXT_OPTIONS_CLIP, DWRITE_MEASURING_MODE_NATURAL) } }
    pub fn relogio(&self, r: Ret, hora: &str, data: &str, c: Cor) {
        for (dy, cc) in [(1., if c.r > 0.5 { Cor::PRETO.com(0.5) } else { Cor::BRANCO.com(0.6) }), (0., c)] { self.escrever(hora, &self.hora, Ret::novo(r.x, r.y + 2. + dy, r.w, 14.), cc); self.escrever(data, &self.data, Ret::novo(r.x, r.y + 15.5 + dy, r.w, 13.), cc); }
    }
    pub fn simbolo(&self, s: &str, r: Ret, c: Cor) { self.escrever(s, &self.simb, Ret { y: r.y + 1., ..r }, Cor::PRETO.com(0.45)); self.escrever(s, &self.simb, r, c) }
    pub fn titulo(&self, s: &str, r: Ret) { for (dy, c) in [(1., Cor::PRETO.com(0.7)), (0., Cor::BRANCO)] { self.escrever(s, &self.titulo, Ret { y: r.y + dy, ..r }, c) } }
    pub fn rotulo_liso(&self, s: &str, r: Ret, c: Cor) { self.escrever(s, &self.titulo, r, c) }
    pub fn rotulo(&self, s: &str, r: Ret, c: Cor) { if c.r > 0.5 { self.escrever(s, &self.titulo, Ret { y: r.y + 1., ..r }, Cor::PRETO.com(0.6)) } self.escrever(s, &self.titulo, r, c) }
    pub fn etiqueta(&self, s: &str, centro: f32, y: f32, larg: f32, a: f32) {
        let t: Vec<u16> = s.encode_utf16().collect(); let mut m = DWRITE_TEXT_METRICS::default();
        unsafe { if let Ok(l) = self.escreve.CreateTextLayout(&t, &self.nome, 2000., 24.) { let _ = l.GetMetrics(&mut m); } }
        let w = m.width + 18.; let r = Ret::novo((centro - w / 2.).clamp(4., (larg - w - 4.).max(4.)), y, w, 22.);
        self.cheio(r, 6., Cor { r: 0.27, g: 0.37, b: 0.47, a: 0.92 * a }, Cor { r: 0.05, g: 0.11, b: 0.19, a: 0.92 * a }); self.borda(r, 6., Cor::BRANCO.com(0.5 * a), Cor::BRANCO.com(0.5 * a), 1.); self.escrever(s, &self.nome, r, Cor::BRANCO.com(a));
    }

    /// Botao Iniciar padrao: gota de vidro com uma folha.
    pub fn orbe(&self, cx: f32, cy: f32, d: f32, t: &Tema) {
        self.bola(cx, cy, d / 2., d / 2., d * 0.3, t.orbe_claro, t.orbe_escuro);
        unsafe {
            if let Ok(g) = self.fab.CreatePathGeometry() {
                if let Ok(s) = g.Open() {
                    let p = |x: f32, y: f32| v(cx + d * x, cy + d * y); let b = |a, b, c| D2D1_BEZIER_SEGMENT { point1: a, point2: b, point3: c };
                    s.BeginFigure(p(-0.22, 0.2), D2D1_FIGURE_BEGIN_FILLED); s.AddBezier(&b(p(-0.3, -0.18), p(0.02, -0.28), p(0.25, -0.24))); s.AddBezier(&b(p(0.27, 0.06), p(0.1, 0.27), p(-0.22, 0.2))); s.EndFigure(D2D1_FIGURE_END_CLOSED); let _ = s.Close();
                    self.rt().FillGeometry(&g, &self.descida(Ret::novo(cx, cy - d * 0.28, 1., d * 0.52), Cor::BRANCO, Cor { r: 0.75, g: 1., b: 0.67, a: 0.92 }), None);
                }
            }
        }
        self.linha(cx - d * 0.26, cy + d * 0.27, cx + d * 0.12, cy - d * 0.12, t.orbe_escuro.com(0.6), 1.);
        let topo = Ret::novo(cx - d * 0.37, cy - d * 0.46, d * 0.74, d * 0.46);
        unsafe { self.rt().FillEllipse(&D2D1_ELLIPSE { point: v(cx, topo.y + topo.a / 2.), radiusX: topo.w / 2., radiusY: topo.a / 2. }, &self.descida(topo, Cor::BRANCO.com(0.84), Cor::BRANCO.com(0.05))) }
        self.elipse(cx, cy, d / 2., d / 2., Cor::BRANCO.com(0.67), 1.1);
    }
}
