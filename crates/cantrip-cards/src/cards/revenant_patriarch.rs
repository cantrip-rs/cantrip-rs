use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "If {W} was spent to cast it" (CR 603.4, 601.2h): any white mana of the whole payment, generic part included. One put onto the
/// battlefield without being cast has had nothing spent.
fn white_mana_was_spent_to_cast_it(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).spent.get(Mana::W) >= 1
}

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[triggered(
        THIS_ENTERS,
        effects::target_player_skips_their_next_combat_phase,
        "When this creature enters, if {W} was spent to cast it, target player skips their next combat phase.",
    )
    .targets(&[targets::PLAYER])
    .condition(white_mana_was_spent_to_cast_it)],
    ..oracle::REVENANT_PATRIARCH
};
