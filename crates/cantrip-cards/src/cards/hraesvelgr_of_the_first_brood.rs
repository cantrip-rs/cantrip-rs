use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When Hraesvelgr enters and whenever you cast a noncreature spell" (CR 603.2, 603.6a): one ability with two events, this
/// permanent entering or a noncreature spell its controller casts, judged on the spell as it stands on the stack (CR 601.2i).
/// Shiva's Aid is the ability that prints this pair.
fn enters_or_you_cast_a_noncreature_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event).or_else(|| triggers::noncreature_spell_you_cast(q, me, event))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        triggered(
            when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::SPELL_CAST.0), enters_or_you_cast_a_noncreature_spell),
            effects::target_creature_gets_and_cant_be_blocked_this_turn::<1, 0>,
            "Shiva's Aid \u{2014} When Hraesvelgr enters and whenever you cast a noncreature spell, target creature gets +1/+0 until end of turn and can't be blocked this turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::HRAESVELGR_OF_THE_FIRST_BROOD
};
