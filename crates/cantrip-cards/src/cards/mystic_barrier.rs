use cantrip_api::*;
use cantrip_mechanics::{choose, combat, triggers};
use cantrip_oracle as oracle;

/// "Choose left or right" (CR 607.2f): kept by this enchantment for its other ability; a later choice replaces it.
fn choose_left_or_right(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    let index = choose::option(g, item.controller, item.object, card, 0..2)?;
    let by = g.linked(item);
    g.remember_chosen(by, ChosenValue::Option(ChosenOption { card, index }));
    Ok(())
}

/// The last chosen direction (`combat::attack_only_the_nearest_opponent`).
fn attack_only_the_nearest_opponent(q: &dyn Query, asker: &Asker, attacker: ObjectId, attacked: Target) -> bool {
    combat::attack_only_the_nearest_opponent(q, asker, &CARD, attacker, attacked)
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[attack_only_the_nearest_opponent],
    labels: &["left", "right"],
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_YOUR_UPKEEP,
        choose_left_or_right,
        "When this enchantment enters and at the beginning of your upkeep, choose left or right.",
    )],
    ..oracle::MYSTIC_BARRIER
};
