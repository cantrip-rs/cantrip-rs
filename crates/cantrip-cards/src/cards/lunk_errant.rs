use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks alone, it gets +1/+1 and gains trample until end of turn" (CR 611.2a, 613.4c, 702.19): one
/// instruction of two continuous effects from this creature, both of which do nothing once it has left the battlefield (CR 400.7).
fn pump_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets_and_gains(g, item, 1, 1, Keyword::Trample)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS_ALONE,
        pump_and_trample,
        "Whenever this creature attacks alone, it gets +1/+1 and gains trample until end of turn.",
    )],
    ..oracle::LUNK_ERRANT
};
