use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "It loses flanking until end of turn" (CR 702.25a, 613.1f): the creature the ability is about, every instance of flanking it has as
/// this resolves; flanking it gains later in the turn it keeps.
fn it_loses_flanking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        g.add_effect(item.object, creature, EffectKind::LoseFlanking, Duration::EndOfTurn);
    }
    Ok(())
}

/// "Whenever a creature without flying attacks you" (CR 508.3a): judged as it is declared as an attacker, so one that gains or
/// loses flying later changes nothing.
fn creature_without_flying_attacks_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, .. } = event else { return None };
    if q.chars(*attacker).has(Keyword::Flying) { None } else { triggers::creature_attacks_you(q, me, event) }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::CREATURE_ATTACKS_YOU, it_loses_flanking, "Whenever a creature attacks you, it loses flanking until end of turn."),
        triggered(
            when_asked(EventMask::ATTACKS, creature_without_flying_attacks_you),
            effects::damage_that_creature::<1>,
            "Whenever a creature without flying attacks you, this enchantment deals 1 damage to it.",
        ),
    ],
    ..oracle::BARBED_FOLIAGE
};
