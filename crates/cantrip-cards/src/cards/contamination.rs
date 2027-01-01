use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice this enchantment unless you sacrifice a creature." (CR 118.12a, 701.21a): chosen as
/// the ability resolves (the card's ruling).
fn sacrifice_unless_you_sacrifice_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, sacrifice(1, targets::filters::creature))
}

/// "If a land is tapped for mana" (CR 106.12b).
fn land(q: &dyn Query, _: &Asker, permanent: ObjectId, _: PlayerId) -> bool {
    q.chars(permanent).is(CardType::Land)
}

/// "... it produces {B} instead of any other type and amount." (CR 106.12b, 614.1a): one black mana in place of all the land would
/// make.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        sacrifice_unless_you_sacrifice_a_creature,
        "At the beginning of your upkeep, sacrifice this enchantment unless you sacrifice a creature.",
    )],
    replacements: &[fixed_mana_replacement(1, land, Mana::B, 1, "produces {B} instead")],
    ..oracle::CONTAMINATION
};
