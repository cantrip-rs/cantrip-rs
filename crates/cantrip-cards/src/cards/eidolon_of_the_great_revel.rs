use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a player casts a spell with mana value 3 or less" (CR 601.2i, 603.2, 202.3): any player, its controller too;
/// the mana value it has on the stack, an {X} counted as chosen (CR 202.3e), whatever was paid (the 2018-03-16 rulings).
fn a_player_casts_a_small_spell(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if q.mana_value(*spell) <= 3 => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::SPELL_CAST, a_player_casts_a_small_spell),
        |g, item| effects::damage_that_player(g, item, 2),
        "Whenever a player casts a spell with mana value 3 or less, this creature deals 2 damage to that player.",
    )],
    ..oracle::EIDOLON_OF_THE_GREAT_REVEL
};
