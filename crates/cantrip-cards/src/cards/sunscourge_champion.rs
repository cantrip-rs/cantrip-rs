use cantrip_api::*;
use cantrip_mechanics::{effects, eternalize, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you gain life equal to its power" (`effects::gain_life_equal_to_its_power`). The 4/4 token copy
/// made by eternalize (CR 702.129a) enters with this ability too, so it gains 4.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::gain_life_equal_to_its_power,
            "When this creature enters, you gain life equal to its power.",
        ),
        eternalize::ability_discarding_a_card(
            mana("{2}{W}{W}"),
            "Eternalize—{2}{W}{W}, Discard a card. ({2}{W}{W}, Discard a card, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Human Wizard with no mana cost. Eternalize only as a sorcery.)",
        ),
    ],
    ..oracle::SUNSCOURGE_CHAMPION
};
