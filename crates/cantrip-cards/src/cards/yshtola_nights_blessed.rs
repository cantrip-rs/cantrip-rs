use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::history::a_player_lost_four_or_more_life;
use cantrip_mechanics::triggers::{noncreature_spell_you_cast, EACH_END_STEP};
use cantrip_oracle as oracle;

/// "Whenever you cast a noncreature spell with mana value 3 or greater" (CR 603.2, 601.2i): the mana value it has on the stack,
/// so the X chosen for it counts (CR 202.3e).
fn noncreature_spell_you_cast_with_mana_value_three_or_greater(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if q.mana_value(*spell) >= 3 => noncreature_spell_you_cast(q, me, event),
        _ => None,
    }
}

/// "Y'shtola deals 2 damage to each opponent and you gain 2 life." Both happen even if Y'shtola has left the battlefield by the
/// time the trigger resolves (CR 113.7a, 608.2h).
fn ping_and_gain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent_and_gain_life(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EACH_END_STEP,
            |g, item| effects::draw(g, item, 1),
            "At the beginning of each end step, if a player lost 4 or more life this turn, you draw a card.",
        )
        .condition(a_player_lost_four_or_more_life),
        triggered(
            when_asked(EventMask::SPELL_CAST, noncreature_spell_you_cast_with_mana_value_three_or_greater),
            ping_and_gain,
            "Whenever you cast a noncreature spell with mana value 3 or greater, Y'shtola deals 2 damage to each opponent and you gain 2 life.",
        ),
    ],
    ..oracle::YSHTOLA_NIGHTS_BLESSED
};
