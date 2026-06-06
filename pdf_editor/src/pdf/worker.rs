use crate::pdf::{
    document::PdfFile,
    renderer::{PageBitmap, PageRenderer},
};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

pub struct RenderRequest {
    pub path: String,
    pub page_index: u16,
    pub zoom: f32,
    pub request_id: u64,
}

pub struct RenderResult {
    pub request_id: u64,
    pub bitmap: crate::error::Result<PageBitmap>,
}

pub struct RenderWorker {
    sender: Sender<RenderRequest>,
    receiver: Receiver<RenderResult>,
}

impl RenderWorker {
    pub fn spawn() -> Self {
        let (req_tx, req_rx) = mpsc::channel::<RenderRequest>();
        let (res_tx, res_rx) = mpsc::channel::<RenderResult>();

        thread::spawn(move || {
            let renderer = PageRenderer::new();
            for request in req_rx {
                let bitmap = PdfFile::open(&request.path)
                    .and_then(|doc| renderer.render_page(&doc, request.page_index, request.zoom));

                if res_tx
                    .send(RenderResult {
                        request_id: request.request_id,
                        bitmap,
                    })
                    .is_err()
                {
                    break; // El receptor fue dropeado — salimos del thread
                }
            }
        });

        Self {
            sender: req_tx,
            receiver: res_rx,
        }
    }

    pub fn send(&self, request: RenderRequest) -> Result<(), mpsc::SendError<RenderRequest>> {
        self.sender.send(request)
    }

    pub fn receiver(&self) -> &Receiver<RenderResult> {
        &self.receiver
    }
}
