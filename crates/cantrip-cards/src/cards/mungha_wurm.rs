use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_oracle as oracle;

/// "You can't untap more than one land during your untap step" (CR 502.3): applies to the untap step of the Wurm's controller.
fn your_untap_step(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player == asker.controller
}

pub static CARD: CardDef = CardDef {
    untap_limits: &[UntapLimit { applies: your_untap_step, permanents: filters::land, amount: 1 }],
    ..oracle::MUNGHA_WURM
};
