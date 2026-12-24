use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Activate only if you own a card in exile" (CR 602.5b, 108.3): an exiled card is in its owner's part of the zone, face down
/// or not; a token or a copy of a card there is no card (CR 111.1, 707.10).
fn you_own_a_card_in_exile(q: &dyn Query, asker: &Asker) -> bool {
    q.state().zone(Zone::exile(asker.controller)).iter().any(|&id| q.obj(id).is_card())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        ability(
            cost("{3}{U}{U}"),
            effects::this_cant_be_blocked_this_turn,
            "{3}{U}{U}: This creature can't be blocked this turn. Activate only if you own a card in exile.",
        )
        .condition(you_own_a_card_in_exile),
    ],
    ..oracle::DREADLIGHT_MONSTROSITY
};
