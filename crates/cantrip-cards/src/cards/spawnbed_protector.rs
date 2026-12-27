use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Eldrazi creature card from your graveyard" (CR 115.1, 205.3m): an Eldrazi card there (the type read through the source's
/// words, CR 612.2) that is a creature card, not a Kindred one.
fn eldrazi_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Eldrazi])
        && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Creature))
}

/// "Return up to one target Eldrazi creature card from your graveyard to your hand. Create two 1/1 colorless Eldrazi Scion
/// creature tokens with "Sacrifice this token: Add {C}."" (CR 115.6, 608.2c).
fn return_then_create_two_scions(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    tokens::create_eldrazi_scions::<2>(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        return_then_create_two_scions,
        "At the beginning of your end step, return up to one target Eldrazi creature card from your graveyard to your hand. Create two 1/1 colorless Eldrazi Scion creature tokens with \"Sacrifice this token: Add {C}.\"",
    )
    .targets(&[target(eldrazi_creature_card_in_your_graveyard).optional()])],
    ..oracle::SPAWNBED_PROTECTOR
};
