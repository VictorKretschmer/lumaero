//! Pincel: tudo o que aparece na barra e desenhado aqui, em pixels logicos.
use crate::{tema::{Cor, Tema}, win::Superficie};
use std::{cell::{Cell, RefCell}, collections::HashMap};
use windows::{
    core::{w, Interface, Result},
    Win32::{Foundation::RECT, Graphics::{Direct2D::{Common::*, *}, DirectWrite::*, Dxgi::Common::*, Imaging::*}, System::Com::*},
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

pub struct Pincel { fab: ID2D1Factory, tela: Tela, faixa: Cell<(i32, i32)>, linhas: Cell<(i32, i32)>, alvo: RefCell<ID2D1RenderTarget>, desvio: Cell<f32>, degrades: RefCell<HashMap<[u8; 8], Degrade>>, liso: RefCell<Option<ID2D1SolidColorBrush>>, molde: Cell<Option<(Ret, f32)>>, larguras: RefCell<HashMap<(String, u32), f32>>, pub sup: Superficie, hora: IDWriteTextFormat, data: IDWriteTextFormat, titulo: IDWriteTextFormat, simb: IDWriteTextFormat, escreve: IDWriteFactory, tamanhos: RefCell<HashMap<(u32, bool, bool, bool), IDWriteTextFormat>>,
    /// Pedacos prontos: a chave do ultimo desenho e, se ela ja se repetiu, a folha dele.
    prontos: RefCell<HashMap<u8, (u64, Option<ID2D1Bitmap>)>>, #[cfg(test)] pub sem_prontos: Cell<bool> }
/// Junta numa chave so tudo o que decide como um pedaco aparece.
pub fn chave(v: impl std::hash::Hash) -> u64 { use std::hash::*; let mut h = std::collections::hash_map::DefaultHasher::new(); v.hash(&mut h); h.finish() }
impl Cor { pub fn bits(&self) -> [u32; 4] { [self.r, self.g, self.b, self.a].map(f32::to_bits) } }

/// Um degrade ja usado e os pinceis dele, que so mudam de lugar e de transparencia.
struct Degrade { cores: ID2D1GradientStopCollection, reto: Option<ID2D1LinearGradientBrush>, redondo: Option<ID2D1RadialGradientBrush> }
/// Onde o Direct2D pinta. Pelo GDI (`Dc`) ele monta e desmonta uma ponte a cada quadro; numa imagem de memoria (`Mapa`) nao.
enum Tela { Dc(ID2D1DCRenderTarget), Mapa(IWICBitmap) }
type Letras = (ID2D1Factory, IDWriteFactory, [IDWriteTextFormat; 4]);
thread_local! { static LETRAS: std::mem::ManuallyDrop<RefCell<Option<Letras>>> = const { std::mem::ManuallyDrop::new(RefCell::new(None)) }; }

thread_local! { static IMAGENS: std::mem::ManuallyDrop<RefCell<Option<IWICImagingFactory>>> = const { std::mem::ManuallyDrop::new(RefCell::new(None)) }; }
fn fabrica_de_imagens() -> Option<IWICImagingFactory> { IMAGENS.with(|f| { let mut f = f.borrow_mut(); if f.is_none() { *f = unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }.ok() } f.clone() }) }
impl Pincel {
    /// Desenha por processador de proposito: a faixa e pequena, e carregar o driver de video custaria dezenas de MB.
    pub fn novo(w: i32, a: i32, escala: f32) -> Result<Pincel> {
        unsafe {
            let (fab, escreve, [hora, data, titulo, simb]) = Self::letras()?;
            let prop = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE, pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96. * escala, dpiY: 96. * escala, ..Default::default()
            };
            let mapa = if cfg!(test) && std::env::var("DC").is_ok() { None } else { fabrica_de_imagens().and_then(|f| f.CreateBitmap(w.max(1) as u32, a.max(1) as u32, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnDemand).ok()) };
            let (rt, tela): (ID2D1RenderTarget, Tela) = match mapa.and_then(|m| fab.CreateWicBitmapRenderTarget(&m, &prop).ok().map(|r| (r, Tela::Mapa(m)))) { Some(q) => q, None => { let d = fab.CreateDCRenderTarget(&prop)?; (d.cast()?, Tela::Dc(d)) } };
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            Ok(Pincel { simb, fab, alvo: RefCell::new(rt), tela, faixa: Cell::new((0, 0)), linhas: Default::default(), desvio: Cell::new(0.), degrades: Default::default(), liso: Default::default(), molde: Default::default(), larguras: Default::default(), sup: Superficie::nova(w, a)?, hora, data, titulo, escreve, tamanhos: RefCell::new(HashMap::new()), prontos: Default::default(), #[cfg(test)] sem_prontos: Cell::new(false) })
        }
    }
    /// Letras e fabricas sao as mesmas para todas as janelas.
    fn letras() -> Result<Letras> {
        if let Some(l) = LETRAS.with(|l| l.borrow().clone()) { return Ok(l); }
        unsafe {
            let fab: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let escreve: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let fmt = |peso, t, centro: bool| -> Result<IDWriteTextFormat> {
                let f = escreve.CreateTextFormat(w!("Segoe UI"), None, peso, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, t, w!("pt-br"))?; f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                if centro { f.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)? }
                else { f.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &escreve.CreateEllipsisTrimmingSign(&f)?)? }
                f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?; Ok(f)
            };
            let (hora, data, titulo) = (fmt(DWRITE_FONT_WEIGHT_SEMI_BOLD, 11.5, true)?, fmt(DWRITE_FONT_WEIGHT_NORMAL, 9.5, true)?, fmt(DWRITE_FONT_WEIGHT_NORMAL, 11.5, false)?);
            let simb = escreve.CreateTextFormat(w!("Segoe Fluent Icons"), None, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, 14., w!("pt-br"))?; simb.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?; simb.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            let l = (fab, escreve, [hora, data, titulo, simb]); LETRAS.with(|g| *g.borrow_mut() = Some(l.clone())); Ok(l)
        }
    }
    pub fn comecar(&self) { self.comecar_em(0, self.sup.w) }
    /// Redesenha so uma faixa (em pixels); o resto da imagem fica como estava.
    pub fn comecar_em(&self, x0: i32, x1: i32) { unsafe {
        let x0 = x0.max(0); let x1 = x1.min(self.sup.w); self.faixa.set((x0, x1)); self.linhas.set((0, self.sup.a)); let rt = self.rt();
        if let Tela::Dc(d) = &self.tela { let _ = d.BindDC(self.sup.dc, &RECT { left: x0, top: 0, right: x1, bottom: self.sup.a }); self.desvio.set(-x0 as f32 / self.escala()) }
        rt.BeginDraw(); rt.SetTransform(&self.base()); if let Tela::Mapa(_) = &self.tela { let k = self.escala(); rt.PushAxisAlignedClip(&D2D_RECT_F { left: x0 as f32 / k, top: 0., right: x1 as f32 / k, bottom: self.sup.a as f32 / k + 1. }, D2D1_ANTIALIAS_MODE_ALIASED) } rt.Clear(Some(&D2D1_COLOR_F::default()));
    } }
    /// Igual a `comecar`, mas so mexe em um pedaco. A superficie continua do mesmo tamanho: trocar custa caro.
    pub fn comecar_area(&self, r: Ret) { unsafe { let k = self.escala(); let c = |a: f32, b: f32, m: i32| ((a * k).floor().clamp(0., m as f32) as i32 - 1, (b * k).ceil().clamp(0., m as f32) as i32 + 1); let q = |(a, b): (i32, i32), m: i32| (a.max(0), b.min(m)); self.faixa.set(q(c(r.x, r.dir(), self.sup.w), self.sup.w)); self.linhas.set(q(c(r.y, r.base(), self.sup.a), self.sup.a)); if let Tela::Dc(d) = &self.tela { let _ = d.BindDC(self.sup.dc, &RECT { left: 0, top: 0, right: self.sup.w, bottom: self.sup.a }); } self.desvio.set(0.); self.rt().BeginDraw(); self.rt().SetTransform(&self.base()); self.rt().PushAxisAlignedClip(&r.d2(), D2D1_ANTIALIAS_MODE_ALIASED); self.rt().Clear(Some(&D2D1_COLOR_F::default())); } }
    pub fn terminar_area(&self) { unsafe { self.rt().PopAxisAlignedClip(); let _ = self.rt().EndDraw(None, None); } self.entregar() }
    fn base(&self) -> Matrix3x2 { Matrix3x2 { M31: self.desvio.get(), ..Matrix3x2::identity() } }
    fn rt(&self) -> ID2D1RenderTarget { self.alvo.borrow().clone() }
    /// Desenha em uma folha separada, para reaproveitar em varios quadros.
    pub fn folha(&self, f: impl FnOnce()) -> Option<ID2D1Bitmap> {
        unsafe { let c = self.rt().CreateCompatibleRenderTarget(None, None, None, D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS_NONE).ok()?; let antes = self.alvo.replace(c.cast().ok()?); c.BeginDraw(); c.Clear(Some(&D2D1_COLOR_F::default())); f(); let r = c.EndDraw(None, None); self.alvo.replace(antes); r.ok()?; c.GetBitmap().ok() }
    }
    /// Folha de qualquer tamanho que vai recebendo desenhos aos poucos.
    pub fn rolo(&self, w: f32, a: f32) -> Option<ID2D1BitmapRenderTarget> { unsafe { let c = self.rt().CreateCompatibleRenderTarget(Some(&D2D_SIZE_F { width: w, height: a }), None, None, D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS_NONE).ok()?; c.BeginDraw(); c.Clear(Some(&D2D1_COLOR_F::default())); c.EndDraw(None, None).ok()?; Some(c) } }
    pub fn no_rolo(&self, c: &ID2D1BitmapRenderTarget, f: impl FnOnce()) -> Option<ID2D1Bitmap> { unsafe { let antes = self.alvo.replace(c.cast().ok()?); c.BeginDraw(); f(); let r = c.EndDraw(None, None); self.alvo.replace(antes); r.ok()?; c.GetBitmap().ok() } }
    /// Desenha `f` ou, se nada mudou desde o quadro passado, copia a folha pronta. So na folha inteira (`comecar`).
    /// Enquanto a chave muda a cada quadro (o mouse acendendo um botao) nao guarda nada: seria trabalho dobrado.
    pub fn guardado(&self, n: u8, chave: u64, f: impl Fn()) {
        #[cfg(test)] if self.sem_prontos.get() { return f(); }
        let antes = self.prontos.borrow().get(&n).cloned(); let folha = match antes { Some((k, Some(b))) if k == chave => Some(b), Some((k, None)) if k == chave => self.folha(&f), _ => None };
        match &folha { Some(b) => { let z = unsafe { b.GetSize() }; self.imagem(b, Ret::novo(0., 0., z.width, z.height), 1.) } None => f() } self.prontos.borrow_mut().insert(n, (chave, folha));
    }
    pub fn terminar(&self) { unsafe { let rt = self.rt(); if let Tela::Mapa(_) = &self.tela { rt.PopAxisAlignedClip() } let _ = rt.EndDraw(None, None); } self.entregar() }
    /// Copia a faixa pintada para a memoria que o Windows exibe.
    fn entregar(&self) {
        let Tela::Mapa(m) = &self.tela else { return }; let ((x0, x1), (y0, y1)) = (self.faixa.get(), self.linhas.get()); if x1 <= x0 || y1 <= y0 { return; }
        unsafe { let r = WICRect { X: x0, Y: y0, Width: x1 - x0, Height: y1 - y0 }; let Ok(t) = m.Lock(&r, WICBitmapLockRead.0 as u32) else { return }; let (mut n, mut p) = (0, std::ptr::null_mut()); let Ok(passo) = t.GetStride() else { return }; if t.GetDataPointer(&mut n, &mut p).is_ok() { self.sup.receber(p, passo as usize, (x0, x1), (y0, y1)) } }
    }

    pub fn bitmap(&self, px: &[u8], w: u32, a: u32) -> Option<ID2D1Bitmap> {
        let p = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96., dpiY: 96. };
        unsafe { self.rt().CreateBitmap(D2D_SIZE_U { width: w, height: a }, Some(px.as_ptr() as *const _), w * 4, &p).ok() }
    }
    pub fn imagem(&self, b: &ID2D1Bitmap, r: Ret, alfa: f32) { unsafe { self.rt().DrawBitmap(b, Some(&r.d2()), alfa, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None) } }

    /// Escurece so onde a figura tem cor, sem tocar no fundo.
    pub fn escurecer(&self, b: &ID2D1Bitmap, r: Ret, k: f32) { unsafe { let t = self.rt(); let m = t.GetAntialiasMode(); t.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED); t.FillOpacityMask(b, &self.cor(Cor::PRETO.com(k)), D2D1_OPACITY_MASK_CONTENT_GRAPHICS, Some(&r.d2()), None); t.SetAntialiasMode(m) } }

    /// Mancha com transicao de cima para baixo.
    pub fn disco_em(&self, cx: f32, cy: f32, rx: f32, ry: f32, a: Cor, b: Cor) { unsafe { self.rt().FillEllipse(&D2D1_ELLIPSE { point: v(cx, cy), radiusX: rx, radiusY: ry }, &self.descida(Ret::novo(cx - rx, cy - ry, rx * 2., ry * 2.), a, b)) } }
    pub fn poligono(&self, q: &[(f32, f32)], a: Cor, b: Cor) {
        let Some(ini) = q.first() else { return }; let (y0, y1) = q.iter().fold((f32::MAX, f32::MIN), |(m, n), p| (m.min(p.1), n.max(p.1)));
        unsafe { let Ok(g) = self.fab.CreatePathGeometry() else { return }; let Ok(s) = g.Open() else { return }; s.BeginFigure(v(ini.0, ini.1), D2D1_FIGURE_BEGIN_FILLED); let l: Vec<Vector2> = q[1..].iter().map(|p| v(p.0, p.1)).collect(); s.AddLines(&l); s.EndFigure(D2D1_FIGURE_END_CLOSED); if s.Close().is_ok() { self.rt().FillGeometry(&g, &self.descida(Ret::novo(0., y0, 1., (y1 - y0).max(0.1)), a, b), None) } }
    }
    /// Desenha tudo de `f` com uma transparencia so.
    pub fn camada(&self, r: Ret, alfa: f32, f: impl FnOnce()) { if alfa > 0.995 { return f(); } unsafe { let p = D2D1_LAYER_PARAMETERS { contentBounds: r.d2(), maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, maskTransform: Matrix3x2::identity(), opacity: alfa, ..Default::default() }; self.rt().PushLayer(&p, None); f(); self.rt().PopLayer() } }

    /// Copia so um pedaco da folha, no mesmo lugar.
    pub fn recorte(&self, b: &ID2D1Bitmap, r: Ret, alfa: f32) { unsafe { self.rt().DrawBitmap(b, Some(&r.d2()), alfa, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, Some(&r.d2())) } }
    /// Leva um pedaco da folha para outro lugar e tamanho.
    pub fn carimbo(&self, b: &ID2D1Bitmap, de: Ret, para: Ret, alfa: f32) { unsafe { self.rt().DrawBitmap(b, Some(&para.d2()), alfa, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, Some(&de.d2())) } }
    /// Um pincel so, que troca de cor: o desenho ja feito guarda a cor que ele tinha.
    fn cor(&self, c: Cor) -> ID2D1Brush { let mut l = self.liso.borrow_mut(); let b = l.get_or_insert_with(|| unsafe { self.rt().CreateSolidColorBrush(&cf(c), None).unwrap() }); unsafe { b.SetColor(&cf(c)) } b.clone().into() }
    /// Criar degrade e pincel custa caro, entao guarda os ja usados. A transparencia geral fica fora (segundo valor), para animacoes reaproveitarem.
    fn degrade<T>(&self, a: Cor, b: Cor, f: impl FnOnce(&mut Degrade, f32) -> T) -> T {
        let m = a.a.max(b.a).max(0.001); let q = |c: Cor| [c.r, c.g, c.b, c.a / m].map(|v| (v * 255.).round() as u8); let (x, y) = (q(a), q(b)); let mut k = [0u8; 8]; k[..4].copy_from_slice(&x); k[4..].copy_from_slice(&y);
        let mut g = self.degrades.borrow_mut(); if g.len() > 400 { g.clear() }
        f(g.entry(k).or_insert_with(|| { let c = |v: [u8; 4]| { let f = |i: usize| v[i] as f32 / 255.; D2D1_COLOR_F { r: f(0), g: f(1), b: f(2), a: f(3) } }; Degrade { cores: unsafe { self.rt().CreateGradientStopCollection(&[D2D1_GRADIENT_STOP { position: 0., color: c(x) }, D2D1_GRADIENT_STOP { position: 1., color: c(y) }], D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP).unwrap() }, reto: None, redondo: None } }), m)
    }
    fn reta(&self, p0: Vector2, p1: Vector2, a: Cor, b: Cor) -> ID2D1Brush {
        self.degrade(a, b, |d, m| unsafe { let Degrade { cores, reto, .. } = d; let q = reto.get_or_insert_with(|| self.rt().CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: p0, endPoint: p1 }, None, &*cores).unwrap()); q.SetStartPoint(p0); q.SetEndPoint(p1); q.SetOpacity(m); q.clone().into() })
    }
    fn descida(&self, r: Ret, a: Cor, b: Cor) -> ID2D1Brush { self.reta(v(r.x, r.y), v(r.x, r.base()), a, b) }

    /// Preenche com degrade de cima para baixo; `raio` 0 = cantos retos.
    pub fn cheio(&self, r: Ret, raio: f32, a: Cor, b: Cor) { let raio = match self.molde.get() { Some((m, q)) if m == r => q, _ => raio }; let p = if a == b { self.cor(a) } else { self.descida(r, a, b) }; unsafe { self.rt().FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r.d2(), radiusX: raio, radiusY: raio }, &p) } }
    /// Degrade da esquerda para a direita.
    pub fn deitado(&self, r: Ret, a: Cor, b: Cor) { let p = self.reta(v(r.x, r.y), v(r.dir(), r.y), a, b); unsafe { self.rt().FillRectangle(&r.d2(), &p) } }
    pub fn borda(&self, r: Ret, raio: f32, a: Cor, b: Cor, esp: f32) { let p = if a == b { self.cor(a) } else { self.descida(r, a, b) }; unsafe { self.rt().DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r.d2(), radiusX: raio, radiusY: raio }, &p, esp, None) } }
    pub fn linha(&self, x0: f32, y0: f32, x1: f32, y1: f32, c: Cor, esp: f32) { unsafe { self.rt().DrawLine(v(x0, y0), v(x1, y1), &self.cor(c), esp, None) } }
    pub fn elipse(&self, cx: f32, cy: f32, rx: f32, ry: f32, c: Cor, esp: f32) { unsafe { self.rt().DrawEllipse(&D2D1_ELLIPSE { point: v(cx, cy), radiusX: rx, radiusY: ry }, &self.cor(c), esp, None) } }
    /// Mancha de luz que some nas bordas.
    pub fn halo(&self, cx: f32, cy: f32, rx: f32, ry: f32, c: Cor, a: f32) { if a > 0.004 { self.bola(cx, cy, rx, ry, 0., c.com(a), c.com(0.)) } }
    pub fn disco(&self, cx: f32, cy: f32, rx: f32, ry: f32, dentro: Cor, fora: Cor) { self.bola(cx, cy, rx, ry, 0., dentro, fora) }
    /// Desenha girado em volta de um ponto (radianos).
    pub fn girado(&self, g: f32, cx: f32, cy: f32, f: impl FnOnce()) {
        let (s, c) = g.sin_cos(); unsafe { self.rt().SetTransform(&Matrix3x2 { M11: c, M12: s, M21: -s, M22: c, M31: cx - c * cx + s * cy + self.desvio.get(), M32: cy - s * cx - c * cy }); f(); self.rt().SetTransform(&self.base()) }
    }
    /// Letra inclinada, sem precisar de outra fonte.
    pub fn inclinado(&self, k: f32, cy: f32, f: impl FnOnce()) { unsafe { self.rt().SetTransform(&Matrix3x2 { M11: 1., M12: 0., M21: -k, M22: 1., M31: k * cy + self.desvio.get(), M32: 0. }); f(); self.rt().SetTransform(&self.base()) } }
    /// Desenha deslocado e com outro tamanho em volta de um ponto.
    pub fn posto(&self, dx: f32, dy: f32, k: f32, cx: f32, cy: f32, f: impl FnOnce()) { unsafe { self.rt().SetTransform(&Matrix3x2 { M11: k, M12: 0., M21: 0., M22: k, M31: cx * (1. - k) + dx + self.desvio.get(), M32: cy * (1. - k) + dy }); f(); self.rt().SetTransform(&self.base()) } }
    /// Girado em volta de um ponto e deslocado, de uma vez.
    pub fn torto(&self, g: f32, dx: f32, dy: f32, cx: f32, cy: f32, f: impl FnOnce()) { let (s, c) = g.sin_cos(); unsafe { self.rt().SetTransform(&Matrix3x2 { M11: c, M12: s, M21: -s, M22: c, M31: cx - c * cx + s * cy + dx + self.desvio.get(), M32: cy - s * cx - c * cy + dy }); f(); self.rt().SetTransform(&self.base()) } }
    /// Pixels da tela para cada unidade de desenho.
    pub fn escala(&self) -> f32 { let (mut x, mut y) = (96., 96.); unsafe { self.rt().GetDpi(&mut x, &mut y) } x / 96. }
    pub fn bola(&self, cx: f32, cy: f32, rx: f32, ry: f32, foco: f32, dentro: Cor, fora: Cor) {
        let b = self.degrade(dentro, fora, |d, m| unsafe { let Degrade { cores, redondo, .. } = d; let q = redondo.get_or_insert_with(|| self.rt().CreateRadialGradientBrush(&D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: v(cx, cy), gradientOriginOffset: v(0., foco), radiusX: rx, radiusY: ry }, None, &*cores).unwrap()); q.SetCenter(v(cx, cy)); q.SetGradientOriginOffset(v(0., foco)); q.SetRadiusX(rx); q.SetRadiusY(ry); q.SetOpacity(m); q.clone() });
        unsafe {
            if let (Some((r, raio)), true) = (self.molde.get(), fora.a == 0.) { return self.rt().FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r.d2(), radiusX: raio, radiusY: raio }, &b); }
            self.rt().FillEllipse(&D2D1_ELLIPSE { point: v(cx, cy), radiusX: rx, radiusY: ry }, &b)
        }
    }

    /// Como `dentro`, para luzes (`halo`) e para encher a forma toda (`cheio` com o mesmo `r`): cada uma ja nasce cortada na forma,
    /// sem a folha a parte que o recorte redondo exige. O que mais for pintado aqui nao e cortado.
    pub fn moldado(&self, r: Ret, raio: f32, f: impl FnOnce()) { if raio <= 0. { return self.dentro(r, raio, f); } let antes = self.molde.replace(Some((r, raio))); f(); self.molde.set(antes) }
    /// Desenha so dentro do retangulo arredondado.
    pub fn dentro(&self, r: Ret, raio: f32, f: impl FnOnce()) {
        unsafe {
            if raio <= 0. { self.rt().PushAxisAlignedClip(&r.d2(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE); f(); self.rt().PopAxisAlignedClip(); return; }
            let Ok(g) = self.fab.CreateRoundedRectangleGeometry(&D2D1_ROUNDED_RECT { rect: r.d2(), radiusX: raio, radiusY: raio }) else { return };
            let mut p = D2D1_LAYER_PARAMETERS { contentBounds: r.d2(), geometricMask: std::mem::ManuallyDrop::new(g.cast().ok()), maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, maskTransform: Matrix3x2::identity(), opacity: 1., ..Default::default() };
            self.rt().PushLayer(&p, None); f(); self.rt().PopLayer(); std::mem::ManuallyDrop::drop(&mut p.geometricMask);
        }
    }

    /// Medir letra e caro, e a barra pergunta as mesmas larguras a cada quadro. `tam` 0 = a letra dos titulos.
    fn medida(&self, s: &str, tam: f32, f: impl FnOnce() -> f32) -> f32 { let k = (s.to_string(), tam.to_bits()); if let Some(l) = self.larguras.borrow().get(&k) { return *l; } let l = f(); let mut g = self.larguras.borrow_mut(); if g.len() > 300 { g.clear() } g.insert(k, l); l }
    pub fn largura(&self, s: &str) -> f32 { let s = crate::idioma::t(s); self.medida(s, 0., || self.largura_crua(s)) }
    fn largura_crua(&self, s: &str) -> f32 { let t: Vec<u16> = s.encode_utf16().collect(); let mut m = DWRITE_TEXT_METRICS::default(); unsafe { if let Ok(l) = self.escreve.CreateTextLayout(&t, &self.titulo, 4000., 24.) { let _ = l.GetMetrics(&mut m); } } m.width.ceil() }
    fn escrever(&self, s: &str, f: &IDWriteTextFormat, r: Ret, c: Cor) { let t: Vec<u16> = s.encode_utf16().collect(); unsafe { self.rt().DrawText(&t, f, &r.d2(), &self.cor(c), D2D1_DRAW_TEXT_OPTIONS_CLIP, DWRITE_MEASURING_MODE_NATURAL) } }
    pub fn relogio(&self, r: Ret, hora: &str, data: &str, c: Cor) {
        for (dy, cc) in [(1., if c.r > 0.5 { Cor::PRETO.com(0.5) } else { Cor::BRANCO.com(0.6) }), (0., c)] { self.escrever(hora, &self.hora, Ret::novo(r.x, r.y + 2. + dy, r.w, 14.), cc); self.escrever(data, &self.data, Ret::novo(r.x, r.y + 15.5 + dy, r.w, 13.), cc); }
    }
    pub fn simbolo(&self, s: &str, r: Ret, c: Cor) { self.escrever(s, &self.simb, Ret { y: r.y + 1., ..r }, Cor::PRETO.com(0.45)); self.escrever(s, &self.simb, r, c) }
    pub fn titulo(&self, s: &str, r: Ret) { let s = crate::idioma::t(s); for (dy, c) in [(1., Cor::PRETO.com(0.7)), (0., Cor::BRANCO)] { self.escrever(s, &self.titulo, Ret { y: r.y + dy, ..r }, c) } }
    pub fn rotulo(&self, s: &str, r: Ret, c: Cor) { let s = crate::idioma::t(s); if c.r > 0.5 { self.escrever(s, &self.titulo, Ret { y: r.y + 1., ..r }, Cor::PRETO.com(0.6)) } self.escrever(s, &self.titulo, r, c) }
    /// Letra de qualquer tamanho. `simb` usa os sinais do Windows.
    fn letra(&self, tam: f32, forte: bool, centro: bool, simb: bool) -> Option<IDWriteTextFormat> {
        let k = ((tam * 10.) as u32, forte, centro, simb); if let Some(f) = self.tamanhos.borrow().get(&k) { return Some(f.clone()); }
        unsafe {
            let f = self.escreve.CreateTextFormat(if simb { w!("Segoe Fluent Icons") } else { w!("Segoe UI") }, None, if forte { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_NORMAL }, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, tam, w!("pt-br")).ok()?;
            let _ = f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP); if centro { let _ = f.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER); } let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER); if !simb { let s = self.escreve.CreateEllipsisTrimmingSign(&f).ok()?; let _ = f.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &s); }
            self.tamanhos.borrow_mut().insert(k, f.clone()); Some(f)
        }
    }
    pub fn texto(&self, s: &str, r: Ret, tam: f32, forte: bool, centro: bool, c: Cor) { let s = crate::idioma::t(s); if let Some(f) = self.letra(tam, forte, centro, false) { self.escrever(s, &f, r, c) } }
    /// Largura do texto num tamanho qualquer, contando os espacos do fim.
    pub fn largura_de(&self, s: &str, tam: f32) -> f32 { let s = crate::idioma::t(s); self.medida(s, tam, || self.largura_de_crua(s, tam)) }
    fn largura_de_crua(&self, s: &str, tam: f32) -> f32 { let t: Vec<u16> = s.encode_utf16().collect(); let mut m = DWRITE_TEXT_METRICS::default(); if let Some(f) = self.letra(tam, false, false, false) { unsafe { if let Ok(l) = self.escreve.CreateTextLayout(&t, &f, 9000., 40.) { let _ = l.GetMetrics(&mut m); } } } m.widthIncludingTrailingWhitespace }
    pub fn simbolo_de(&self, s: &str, r: Ret, tam: f32, c: Cor) { if let Some(f) = self.letra(tam, false, true, true) { self.escrever(s, &f, r, c) } }
    /// Nome que aparece com o mouse parado, no balao de cada sistema. `k` desfaz o tamanho da barra: o balao original nao cresce com ela.
    pub fn etiqueta(&self, s: &str, centro: f32, y: f32, larg: f32, a: f32, k: f32, t: &Tema) {
        use crate::tema::Estilo::*; let c = |h: u32| { let f = |d: u32| ((h >> d) & 255) as f32 / 255.; Cor { r: f(16), g: f(8), b: f(0), a } }; let claro = t.texto.r < 0.5;
        // (alto, baixo, borda, letra, raio, altura, tamanho, folga dos lados)
        let (f1, f2, bo, l, raio, h, tam, lado) = match t.estilo {
            Win7 | Vista => (c(0xFFFFFF), c(0xE4E5F0), c(0x767676), c(0x575757), 2.5, 20., 12., 6.), Xp => (c(0xFFFFE1), c(0xFFFFE1), c(0), c(0), 0., 19., 11., 4.), Win8 => (c(0xFFFFFF), c(0xFFFFFF), c(0x767676), c(0x575757), 0., 21., 12., 7.),
            Win10 if claro => (c(0xF2F2F2), c(0xF2F2F2), c(0xA0A0A0), c(0x1B1B1B), 0., 24., 12., 8.), Win10 => (c(0x2B2B2B), c(0x2B2B2B), c(0x767676), c(0xFFFFFF), 0., 24., 12., 8.),
            Win11 if claro => (c(0xF9F9F9), c(0xF9F9F9), c(0xD2D2D2), c(0x1B1B1B), 4., 30., 12., 9.), Win11 => (c(0x2C2C2C), c(0x2C2C2C), c(0x161616), c(0xFFFFFF), 4., 30., 12., 9.),
            _ => (Cor { r: 0.27, g: 0.37, b: 0.47, a: 0.92 * a }, Cor { r: 0.05, g: 0.11, b: 0.19, a: 0.92 * a }, Cor::BRANCO.com(0.5 * a), c(0xFFFFFF), 6., 22., 12., 9.) };
        let (h, tam) = (h * k, tam * k); let w = self.largura_de(s, tam) + 2. * lado * k; let r = Ret::novo((centro - w / 2.).clamp(4., (larg - w - 4.).max(4.)), y + 22. - h, w, h);
        if !matches!(t.estilo, Xp | Win8) { for i in 1..4 { let q = i as f32; self.borda(Ret::novo(r.x - q * 0.5 + 0.5, r.y - q * 0.5 + 1.5, r.w + q - 1., r.a + q - 1.), raio * k + q * 0.5, Cor::PRETO.com(0.1 * a / q), Cor::PRETO.com(0.16 * a / q), 1.) } }
        self.cheio(r, raio * k, f1, f2); self.borda(Ret::novo(r.x + 0.5 * k, r.y + 0.5 * k, r.w - k, r.a - k), raio * k, bo, bo, k); self.texto(s, r, tam, false, true, l)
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
