use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{S}: This creature gains haste until end of turn." The creature gets haste as an effect until the cleanup step (CR 611.2a,
/// 514.2), so it may attack the turn it came under control (CR 302.6). Its {S} is one mana from a snow source (CR 107.4h).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::first_target_cant_block_this_turn, "{T}: Target creature can't block this turn.")
            .targets(&[targets::CREATURE]),
        ability(cost("{S}"), |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::Haste),
            "{S}: This creature gains haste until end of turn."),
    ],
    ..oracle::GOBLIN_RIMERUNNER
};
