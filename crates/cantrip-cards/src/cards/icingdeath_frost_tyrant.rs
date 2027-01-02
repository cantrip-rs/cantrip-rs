use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// Icingdeath, Frost Tongue, a legendary white Equipment artifact token (CR 111.4, 205.4a, 301.5).
pub static FROST_TONGUE: CardDef = CardDef {
    name: "Icingdeath, Frost Tongue",
    has_cost: false,
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Artifact]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Equipment]),
    abilities: &[
        triggered(triggers::ATTACHED_CREATURE_ATTACKS_SUBJECT, effects::tap_targets, "Whenever equipped creature attacks, tap target creature defending player controls.")
            .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS]),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0.")],
    text: "Equipped creature gets +2/+0.\nWhenever equipped creature attacks, tap target creature defending player controls.\nEquip {2}",
    ..CardDef::BLANK
};

/// "Create Icingdeath, Frost Tongue ..." (CR 111.1): one under the dead creature's last controller.
fn create_the_frost_tongue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &FROST_TONGUE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        create_the_frost_tongue,
        "When Icingdeath, Frost Tyrant dies, create Icingdeath, Frost Tongue, a legendary white Equipment artifact token with \"Equipped creature gets +2/+0,\" \"Whenever equipped creature attacks, tap target creature defending player controls,\" and equip {2}.",
    )],
    ..oracle::ICINGDEATH_FROST_TYRANT
};

pub static EXTRA: &[&CardDef] = &[&FROST_TONGUE];
