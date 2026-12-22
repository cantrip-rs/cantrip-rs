use cantrip_api::*;
use cantrip_mechanics::{emerge, history::itself_while_it_entered_this_turn, statics::have_hexproof, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[emerge::way(mana("{7}{U}"), targets::filters::creature, "Emerge {7}{U}")],
    statics: &[static_ability(
        Layer::Ability,
        itself_while_it_entered_this_turn,
        have_hexproof,
        "This creature has hexproof as long as it entered this turn.",
    )],
    ..oracle::DROWNYARD_BEHEMOTH
};
