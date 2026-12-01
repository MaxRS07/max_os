/// Generic render target for the 
pub trait RenderTarget {
    fn flush(&mut self);
    fn resize(&mut self, width: usize, height: usize);
    fn destroy(&mut self);
    fn 
}