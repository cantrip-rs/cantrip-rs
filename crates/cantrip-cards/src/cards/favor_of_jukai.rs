use cantrip_api::*;
use cantrip_mechanics::statics::{have_reach, plus_pt};
use cantrip_mechanics::{attach, effects, targets};
use cantrip_oracle as oracle;

/// "As long as enchanted permanent is a creature" (CR 604.1, 613.1d): the permanent this Aura enchants, once it is a creature
/// after the layers before this one. The Aura can enchant a noncreature artifact, which gets none of the creature effects.
fn enchanted_permanent_if_creature(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attach::attached_object(q, source, affected, so_far) && so_far.is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{G}").and(DISCARD_THIS), effects::target_creature_gets_and_gains_reach::<3, 3>, "Channel — {1}{G}, Discard this card: Target creature gets +3/+3 and gains reach until end of turn.")
            .targets(&[targets::CREATURE])
            .from(ZoneKind::Hand),
    ],
    statics: &[
        static_ability(
            Layer::Ability,
            enchanted_permanent_if_creature,
            have_reach,
            "As long as enchanted permanent is a creature, it gets +3/+3 and has reach.",
        ),
        static_ability(
            Layer::PtModify,
            enchanted_permanent_if_creature,
            plus_pt::<3, 3>,
            "As long as enchanted permanent is a creature, it gets +3/+3 and has reach.",
        )
        .continues(),
    ],
    enchant: Some(targets::ARTIFACT_OR_CREATURE),
    ..oracle::FAVOR_OF_JUKAI
};
