use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell that targets a creature you don't control" (CR 603.2, 601.2c): a creature on the battlefield that another
/// player controls is among the spell's targets as it is cast.
fn you_cast_a_spell_that_targets_a_creature_you_dont_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_cast_a_spell_that_targets(q, me, event, |id| {
        targets::permanent(q, id) && q.chars(id).is(CardType::Creature) && q.controller(id) != me.controller
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
            effects::plus_one_counter_on_this,
            "Whenever you cast a spell that targets Legolas, put a +1/+1 counter on Legolas.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_spell_that_targets_a_creature_you_dont_control),
            effects::this_deals_damage_equal_to_its_power_to_first_target,
            "Whenever you cast a spell that targets a creature you don't control, Legolas deals damage equal to its power to up to one target creature.",
        )
        .targets(&[targets::CREATURE.optional()]),
    ],
    ..oracle::LEGOLAS_MASTER_ARCHER
};
