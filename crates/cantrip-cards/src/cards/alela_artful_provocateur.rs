use cantrip_api::*;
use cantrip_mechanics::{statics, tokens};
use cantrip_oracle as oracle;

/// "Whenever you cast an artifact or enchantment spell" (CR 603.2, 601.2i): a spell its controller casts that is an artifact or an
/// enchantment as it stands on the stack, matched once per spell however many of those types it is. Only Alela prints it.
fn you_cast_an_artifact_or_enchantment(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && (q.chars(*spell).is(CardType::Artifact) || q.chars(*spell).is(CardType::Enchantment)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

const ARTIFACT_OR_ENCHANTMENT_SPELL_YOU_CAST: Trigger = when_asked(EventMask::SPELL_CAST, you_cast_an_artifact_or_enchantment);

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_you_control_with_flying,
        statics::plus_pt::<1, 0>,
        "Other creatures you control with flying get +1/+0.",
    )],
    abilities: &[triggered(
        ARTIFACT_OR_ENCHANTMENT_SPELL_YOU_CAST,
        tokens::create_a_faerie,
        "Whenever you cast an artifact or enchantment spell, create a 1/1 blue Faerie creature token with flying.",
    )],
    ..oracle::ALELA_ARTFUL_PROVOCATEUR
};

pub static EXTRA: &[&CardDef] = &[&tokens::FAERIE];
