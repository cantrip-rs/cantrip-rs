use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Whenever a player kicks a spell" (CR 702.33d): any player's spell cast with its kicker paid, judged on the spell as it
/// stands on the stack (`Obj::kicked`, as `kicker::was_kicked` reads it). A copy of a kicked spell is not cast (CR 707.10),
/// so it is no `SpellCast`.
fn a_player_kicks_a_spell(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if q.obj(*spell).kicked > 0 => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, a_player_kicks_a_spell),
        tokens::create_a_saproling,
        "Whenever a player kicks a spell, you create a 1/1 green Saproling creature token.",
    )],
    ..oracle::SAPROLING_INFESTATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
