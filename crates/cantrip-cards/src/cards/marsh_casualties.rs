use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Creatures target player controls get -1/-1 until end of turn. If this spell was kicked, those creatures get -2/-2 until end of
/// turn instead." Each creature the player controls as the spell resolves gets the number chosen from whether the kicker was paid
/// (CR 611.2c, 608.2c, 702.33a); no creature that enters later is affected.
fn marsh_casualties(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.kicked > 0 {
        effects::creatures_target_player_controls_get::<0, -2, -2>(g, item)
    } else {
        effects::creatures_target_player_controls_get::<0, -1, -1>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}")),
    spell: spell(&[targets::PLAYER], marsh_casualties),
    ..oracle::MARSH_CASUALTIES
};
