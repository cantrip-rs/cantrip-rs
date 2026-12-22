use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, history, targets};
use cantrip_oracle as oracle;

/// "This creature deals 1 damage to any target. A creature dealt damage this way can't block this turn" (CR 120.3, 509.1b,
/// 611.2a): the creature is the one the damage was dealt to, read from the damage events. Damage that was prevented restricts
/// nothing, and damage redirected to another creature (CR 614.9) restricts that one.
fn one_damage_and_creature_cant_block(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().head() as usize;
    damage_target(g, item, 0, 1);
    let dealt = history::permanents_dealt_damage_by(g.history(), item.object, before);
    g.end_sentence();
    let creatures: Vec<ObjectId> = dealt.into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::CantBlock, Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// The nightbound face, Ballista Wielder. Nightbound comes from the JSON.
pub static BACK: CardDef = CardDef {
    abilities: &[ability(cost("{2}{R}"), one_damage_and_creature_cant_block, "{2}{R}: This creature deals 1 damage to any target. A creature dealt damage this way can't block this turn.")
        .targets(&[targets::ANY])],
    ..oracle::BALLISTA_WIELDER
};

/// The daybound face, Ballista Watcher. Daybound comes from the JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{R}, {T}"), effects::damage_first_target::<1>, "{2}{R}, {T}: This creature deals 1 damage to any target.")
        .targets(&[targets::ANY])],
    back: Some(&BACK),
    ..oracle::BALLISTA_WATCHER
};
