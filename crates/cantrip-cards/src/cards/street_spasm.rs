use cantrip_api::*;
use cantrip_mechanics::{overload, targets};
use cantrip_oracle as oracle;

/// "Target creature without flying you don't control" (CR 115.1, 109.5, 702.9).
fn creature_without_flying_you_dont_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_WITHOUT_FLYING.filter)(q, asker, t) && (targets::CREATURE_YOU_DONT_CONTROL.filter)(q, asker, t)
}

/// "Street Spasm deals X damage to target creature without flying you don't control." Overloaded (CR 702.96a), it deals X damage to
/// each such creature, all at once (CR 120.3). A target that is no longer legal is not dealt damage (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hits: Vec<(ObjectId, Target, u32)> = overload::affected(g, item, |chars, controller| {
        chars.is(CardType::Creature) && !chars.has(Keyword::Flying) && controller != you
    })
    .into_iter()
    .map(|creature| (item.object, Target::Object(creature), item.x))
    .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_without_flying_you_dont_control)], effect),
    overload: Some(mana("{X}{X}{R}{R}")),
    ..oracle::STREET_SPASM
};
