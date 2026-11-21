use crate::error::*;
use rinf::*;
use std::error::Error;

pub async fn make_listener<InSignal: FailableDartSignal<OutSignal>, OutSignal: RustSignal, F>(
    function: F,
) where
    F: AsyncFn(&InSignal) -> Result<OutSignal, Box<dyn Error + Send + Sync>>,
{
    let receiver = InSignal::get_dart_signal_receiver();
    while let Some(signal_pack) = receiver.recv().await {
        match function(&signal_pack.message).await {
            Ok(output) => output.send_signal_to_dart(),
            Err(err) => {
                error(&err.to_string());
                signal_pack.message.into_fail_signal().send_signal_to_dart();
            }
        }
    }
}

pub trait FailableDartSignal<OutSignal: RustSignal>: DartSignal {
    fn into_fail_signal(self) -> OutSignal;
}

#[macro_export]
macro_rules! derive_failable_dart_signal {
    ($in_signal:ident, $out_signal:ident) => {
        impl FailableDartSignal<$out_signal> for $in_signal {
            fn into_fail_signal(self) -> $out_signal {
                $out_signal::default()
            }
        }
    };
}
#[macro_export]
macro_rules! derive_failable_dart_signal_with_id {
    ($in_signal:ident, $out_signal:ident) => {
        impl FailableDartSignal<$out_signal> for $in_signal {
            fn into_fail_signal(self) -> $out_signal {
                $out_signal {
                    result: None,
                    id: self.id,
                }
            }
        }
    };
}
