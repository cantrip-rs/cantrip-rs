use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Permanent spells you cast" (CR 110.4a): a spell Nissa's controller casts that is a permanent card as the face being cast.
fn permanent_spell_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    player == asker.controller && targets::is_permanent_card(&q.chars(spell))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        effects::you_get_energy::<2>,
        "Landfall \u{2014} Whenever a land you control enters, you get {E}{E} (two energy counters).",
    )],
    // "You may pay eight {E} rather than pay the mana cost for permanent spells you cast." (CR 118.9, 107.14)
    spell_alternatives: &[SpellAlternative {
        text: "Pay eight {E} rather than its mana cost",
        applies: permanent_spell_you_cast,
        cost: InsteadOfManaCost::Energy(8),
        flash: false,
        kind: WayKind::Other,
        gains: None,
        end_step_rider: None,
    }],
    ..oracle::NISSA_WORLDSOUL_SPEAKER
};
