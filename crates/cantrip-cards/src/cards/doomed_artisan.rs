use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Sculptures you control can't attack or block" (CR 508.1c, 509.1b, 613.1f): each Sculpture its controller controls gains both
/// keywords in layer 6 (CR 613.1f). Doomed Artisan prints it.
fn sculptures_cant_attack_or_block(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::CantAttack);
    chars.keywords = chars.keywords.with(Keyword::CantBlock);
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
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sculpture) }>,
        sculptures_cant_attack_or_block,
        "Sculptures you control can't attack or block.",
    )],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        create_a_sculpture,
        "At the beginning of your end step, create a colorless Sculpture artifact creature token with \"This token's power and toughness are each equal to the number of Sculptures you control.\"",
    )],
    ..oracle::DOOMED_ARTISAN
};

pub static EXTRA: &[&CardDef] = &[&SCULPTURE];
