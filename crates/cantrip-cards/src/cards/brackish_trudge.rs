use cantrip_api::*;
use cantrip_mechanics::{effects, history, mana};
use cantrip_oracle as oracle;

/// "This creature enters tapped." (CR 614.1c)
/// "{1}{B}: Return this card from your graveyard to your hand. Activate only if you gained life this turn." Judged as the
/// ability is activated, from the history for its controller (CR 602.5b).
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[ability(cost("{1}{B}"), effects::return_this_to_hand, "{1}{B}: Return this card from your graveyard to your hand. Activate only if you gained life this turn.")
        .from(ZoneKind::Graveyard)
        .condition(history::you_gained_life_this_turn)],
    ..oracle::BRACKISH_TRUDGE
};
