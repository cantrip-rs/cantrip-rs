use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, history, triggers};
use cantrip_oracle as oracle;

fn creature_spell(chars: &Chars) -> bool {
    chars.is(CardType::Creature)
}

/// "The first creature spell you cast each turn costs {2} less to cast." (CR 601.2f, 118.7a): a creature spell cast earlier this
/// turn is the first, whether or not this was on the battlefield for it (the ruling); generic mana only.
fn first_creature_spell_costs_two_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    cost_reduction::first_spell_you_cast_each_turn(q, source, player, costed, 2, creature_spell)
}

/// "Whenever an opponent casts their first noncreature spell each turn" (CR 603.2, 601.2i): spells cast before this was on the
/// battlefield count (the ruling). The caster is the subject ("that player").
fn opponents_first_noncreature_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    if q.chars(*spell).is(CardType::Creature) || !history::first_noncreature_spell_this_turn(q, *spell, *player) {
        return None;
    }
    triggers::an_opponent_casts_a_spell(q, me, event)
}

/// "This enchantment deals 2 damage to that player." (CR 120.3)
fn two_damage_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_that_player(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[first_creature_spell_costs_two_less],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, opponents_first_noncreature_spell),
        two_damage_to_that_player,
        "Whenever an opponent casts their first noncreature spell each turn, this enchantment deals 2 damage to that player.",
    )],
    ..oracle::SHADOW_IN_THE_WARP
};
