use cantrip_api::*;
use cantrip_mechanics::{effects, mana, statics, triggers};
use cantrip_oracle as oracle;

/// "Traxos enters tapped and doesn't untap during your untap step." (CR 614.1d, 502.3): the enters-tapped hook on itself, and its
/// own static that keeps it from untapping, as Phyrexian Ironfoot prints it. "Whenever you cast a historic spell, untap Traxos."
/// (CR 603.1, 701.26b): a cast trigger on the spell, so it resolves above that spell and untaps Traxos even if the spell is countered.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        statics::does_not_untap,
        "Traxos doesn't untap during your untap step.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_historic_spell),
        effects::untap_self,
        "Whenever you cast a historic spell, untap Traxos.",
    )],
    ..oracle::TRAXOS_SCOURGE_OF_KROOG
};
