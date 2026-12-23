use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage to a creature" (CR 603.2, 120.2): any damage, combat or not, dealt to a creature (the
/// damage is recorded only when more than 0 is dealt, CR 120.8). The creature it dealt damage to is the trigger's subject.
fn deals_damage_to_a_creature(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Object(id), amount, .. }
            if *from == source && *amount > 0 && q.chars(*id).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*id))
        }
        _ => None,
    }
}

const DEALS_DAMAGE_TO_A_CREATURE: Trigger = when(EventMask::DAMAGE, deals_damage_to_a_creature);

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to target creature with flying.")
            .targets(&[targets::CREATURE_WITH_FLYING]),
        triggered(
            DEALS_DAMAGE_TO_A_CREATURE,
            effects::tap_that_creature_and_it_doesnt_untap,
            "Whenever this creature deals damage to a creature, tap that creature and it doesn't untap during its controller's next untap step.",
        ),
    ],
    ..oracle::MATSU_TRIBE_SNIPER
};
