use cantrip_api::*;
use cantrip_mechanics::{battle_cry, effects, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Rosarius \u{2014} Whenever this creature attacks, it gains indestructible until end of turn" (CR 702.12b, 611.2a).
fn gains_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gains_until_end_of_turn(g, item, Keyword::Indestructible)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        battle_cry::TRIGGER,
        triggered(
            THIS_ATTACKS,
            gains_indestructible,
            "Rosarius \u{2014} Whenever this creature attacks, it gains indestructible until end of turn.",
        ),
    ],
    ..oracle::PRIMARIS_CHAPLAIN
};
