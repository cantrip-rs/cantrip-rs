use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The Hollow Sentinel, a legendary 3/3 colorless Phyrexian Golem artifact creature token (CR 111.4, 205.4a).
pub static HOLLOW_SENTINEL: CardDef = CardDef {
    name: "The Hollow Sentinel",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Phyrexian, Subtype::Golem]),
    power: Some(3),
    toughness: Some(3),
    ..CardDef::BLANK
};

/// "If you don't control a creature named The Hollow Sentinel, create The Hollow Sentinel" (CR 608.2c): asked as the
/// ability resolves, the name read through the layers.
fn create_the_sentinel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let have_one = g.permanents_of(item.controller).into_iter().any(|id| {
        let chars = g.chars(id);
        chars.is(CardType::Creature) && chars.is_named("The Hollow Sentinel")
    });
    if !have_one {
        tokens::create(g, item.controller, &HOLLOW_SENTINEL, 1)?;
    }
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(
        create_the_sentinel,
        "If you don't control a creature named The Hollow Sentinel, create The Hollow Sentinel, a legendary 3/3 colorless Phyrexian Golem artifact creature token.",
    ),
    mode(
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying, Keyword::Lifelink]).0 }>,
        "Target artifact creature you control gains flying and lifelink until end of turn.",
    )
    .targets(&[targets::ARTIFACT_CREATURE_YOU_CONTROL]),
]);

/// Lifelink and toxic 1 are core keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::YOU_PROLIFERATE,
        &MODAL,
        "Whenever you proliferate, choose one \u{2014}\n\u{2022} If you don't control a creature named The Hollow Sentinel, create The Hollow Sentinel, a legendary 3/3 colorless Phyrexian Golem artifact creature token.\n\u{2022} Target artifact creature you control gains flying and lifelink until end of turn.",
    )],
    ..oracle::VENSER_CORPSE_PUPPET
};

pub static EXTRA: &[&CardDef] = &[&HOLLOW_SENTINEL];
