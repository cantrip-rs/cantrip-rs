use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

fn a_sculpture_you_control(q: &dyn Query, artisan: ObjectId, creature: ObjectId) -> bool {
    q.controller(creature) == q.controller(artisan) && q.chars(creature).has_subtype(q.words(artisan).subtype(Subtype::Sculpture))
}

/// "Sculptures you control can't attack or block" (CR 508.1c, 509.1b): a rule of Doomed Artisan's, no ability the Sculptures gain
/// (CR 113.1a), so a Sculpture that loses all its abilities is still under it.
fn sculptures_cant_attack(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    !a_sculpture_you_control(q, asker.source, attacker)
}

fn sculptures_cant_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    !a_sculpture_you_control(q, source, blocker)
}

/// The colorless Sculpture artifact creature token whose power and toughness are each equal to the number of Sculptures you control
/// (CR 111.1, 604.3). Only Doomed Artisan prints it, so it is defined here.
pub static SCULPTURE: CardDef = CardDef {
    // Colorless (no bits set).
    colors: Some(ColorSet(0)),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_subtype_you_control::<{ lands::sub(Subtype::Sculpture) }>,
        "This token's power and toughness are each equal to the number of Sculptures you control.",
    )
    .lost_pt(0, 0)],
    ..token!(Sculpture)
};

/// "Create a colorless Sculpture artifact creature token" (CR 111.2): one `SCULPTURE` under the ability's controller.
fn create_a_sculpture(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SCULPTURE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[sculptures_cant_attack],
    block_rules: &[sculptures_cant_block],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        create_a_sculpture,
        "At the beginning of your end step, create a colorless Sculpture artifact creature token with \"This token's power and toughness are each equal to the number of Sculptures you control.\"",
    )],
    ..oracle::DOOMED_ARTISAN
};

pub static EXTRA: &[&CardDef] = &[&SCULPTURE];
