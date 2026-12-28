use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::{outlaw, triggers};
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::tokens::{self, TREASURE};
use cantrip_oracle as oracle;

/// "One or more outlaws you control deal combat damage to a player" (CR 510.2, 603.2c, 700.12a): one of the batch, a creature you
/// control with an outlaw creature type as it is now dealing combat damage to a player. The player damaged is the trigger's subject,
/// so one Treasure is created for each player the batch damaged, however many outlaws dealt the damage.
fn outlaw_you_control_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, .. } if outlaw::is_outlaw(&q.chars(*source)) => {
            triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)
        }
        _ => None,
    }
}

/// "Put two +1/+1 counters on each creature you control." (CR 122.1)
fn two_counters_on_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, outlaw_you_control_deals_combat_damage_to_player),
            tokens::create_a_treasure,
            "Whenever one or more outlaws you control deal combat damage to a player, create a Treasure token. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)",
        )
        .sums_per_subject(),
        ability(
            cost("{3}").and(sacrifice(2, filters::treasure)),
            two_counters_on_each_creature,
            "{3}, Sacrifice two Treasures: Put two +1/+1 counters on each creature you control. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::OLIVIA_OPULENT_OUTLAW
};

pub static EXTRA: &[&CardDef] = &[&TREASURE];
