use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a player casts a spell with mana value 3 or less" (CR 202.3, 107.3, 601.2i): any player's spell, its mana value
/// as it stands on the stack, {X} included. The trigger is about its caster.
fn a_player_casts_a_small_spell(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, player, .. } if q.mana_value(spell) <= 3 => Fired::about(Target::Player(player)),
        _ => None,
    }
}

fn two_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_that_player(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::SPELL_CAST, a_player_casts_a_small_spell),
        two_damage,
        "Whenever a player casts a spell with mana value 3 or less, this enchantment deals 2 damage to that player.",
    )],
    ..oracle::PYROSTATIC_PILLAR
};
