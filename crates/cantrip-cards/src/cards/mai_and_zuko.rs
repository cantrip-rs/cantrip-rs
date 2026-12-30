use cantrip_api::*;
use cantrip_mechanics::firebending;
use cantrip_oracle as oracle;

/// "You may cast Ally spells and artifact spells as though they had flash" (CR 601.3b, 702.8a): its controller's spells, each
/// judged as the spell that would be cast (CR 601.3e), "Ally" read through the words of this text (CR 612.2).
fn ally_or_artifact_spell_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    let chars = q.chars(spell);
    caster == asker.controller && (chars.has_subtype(q.words(asker.source).subtype(Subtype::Ally)) || chars.is(CardType::Artifact))
}

pub static CARD: CardDef = CardDef {
    flash_rules: &[ally_or_artifact_spell_you_cast],
    abilities: &[firebending::trigger::<3>(
        "Firebending 3 (Whenever this creature attacks, add {R}{R}{R}. This mana lasts until end of combat.)",
    )],
    ..oracle::MAI_AND_ZUKO
};
