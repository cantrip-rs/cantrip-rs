use cantrip_api::*;
use cantrip_mechanics::{effects, eternalize, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you gain life equal to its power" (CR 119.3, 608.2h): the power it has as the ability resolves,
/// or as it last was on the battlefield if it has left (CR 113.7a); a power of 0 or less gains nothing (CR 107.1b). The 4/4 token
/// copy made by eternalize (CR 702.129a) enters with this ability too, so it gains 4.
fn gain_life_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let life = targets::power_or_last_known(g, item.object).max(0);
    effects::gain_life(g, item, life)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            gain_life_equal_to_its_power,
            "When this creature enters, you gain life equal to its power.",
        ),
        eternalize::ability_discarding_a_card(
            mana("{2}{W}{W}"),
            "Eternalize—{2}{W}{W}, Discard a card. ({2}{W}{W}, Discard a card, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Human Wizard with no mana cost. Eternalize only as a sorcery.)",
        ),
    ],
    ..oracle::SUNSCOURGE_CHAMPION
};
