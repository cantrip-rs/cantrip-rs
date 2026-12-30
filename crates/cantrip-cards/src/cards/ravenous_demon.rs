use cantrip_api::*;
use cantrip_mechanics::{effects, sacrifice_one_of, triggers};
use cantrip_oracle as oracle;

/// The sacrifice cost's filter: "a Human" (CR 205.3m), the Human subtype the card's own words print, read through the source's words
/// so a text-changing effect changes it (CR 612).
fn human(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Human))
}

/// "At the beginning of your upkeep, sacrifice a Human. If you can't, tap this creature and it deals 9 damage to you." (CR 101.3,
/// 701.21a): the Human is sacrificed when one can be; with none, this creature becomes tapped and deals 9 damage to its controller
/// (CR 120.3, 120.4), this creature being the source.
fn sacrifice_a_human_or_tap_and_deal_nine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let human_subtype = g.words(item.object).subtype(Subtype::Human);
    let eligible: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(human_subtype)).collect();
    let sacrificed = sacrifice_one_of(g, item.controller, item.object, 1, eligible)?;
    if sacrificed.is_empty() {
        g.tap(item.object);
        g.damage(item.object, Target::Player(item.controller), 9);
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        sacrifice_a_human_or_tap_and_deal_nine,
        "At the beginning of your upkeep, sacrifice a Human. If you can't, tap this creature and it deals 9 damage to you.",
    )],
    ..oracle::ARCHDEMON_OF_GREED
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, human),
        effects::transform_self,
        "Sacrifice a Human: Transform this creature. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    back: Some(&BACK),
    ..oracle::RAVENOUS_DEMON
};
