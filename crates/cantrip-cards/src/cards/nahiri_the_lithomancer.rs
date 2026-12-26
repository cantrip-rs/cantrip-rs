use cantrip_api::*;
use cantrip_mechanics::{attach, hand, select, statics, tokens};
use cantrip_oracle as oracle;

/// The 1/1 white Kor Soldier creature token.
static KOR_SOLDIER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Kor Soldier)
};

/// The colorless Equipment artifact token named Stoneforged Blade (CR 111.4), with indestructible, "Equipped creature gets +5/+5 and has
/// double strike," and equip {0}.
static STONEFORGED_BLADE: CardDef = CardDef {
    name: "Stoneforged Blade",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    subtypes: SubtypeSet::of(&[Subtype::Equipment]),
    keywords: Keywords::of(&[Keyword::Indestructible]),
    abilities: &[attach::equip(mana("{0}"), "Equip {0}")],
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, statics::have_double_strike, "Equipped creature gets +5/+5 and has double strike."),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<5, 5>, "Equipped creature gets +5/+5 and has double strike.")
            .continues(),
    ],
    text: "Indestructible\nEquipped creature gets +5/+5 and has double strike.\nEquip {0}",
    ..CardDef::BLANK
};

/// −2: "You may put an Equipment card from your hand or graveyard onto the battlefield." (CR 608.2d.)
fn may_put_an_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::may_put_from_hand_or_graveyard_onto_battlefield(g, item.controller, item.object, select::EQUIPMENT_CARD)?;
    Ok(())
}

/// −10: "Create a colorless Equipment artifact token named Stoneforged Blade." (CR 111.1.)
fn create_stoneforged_blade(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &STONEFORGED_BLADE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(2),
            |g, item| attach::create_a_token_and_may_equip_it(g, item, &KOR_SOLDIER),
            "+2: Create a 1/1 white Kor Soldier creature token. You may attach an Equipment you control to it.",
        ),
        ability(loyalty(-2), may_put_an_equipment, "\u{2212}2: You may put an Equipment card from your hand or graveyard onto the battlefield."),
        ability(
            loyalty(-10),
            create_stoneforged_blade,
            "\u{2212}10: Create a colorless Equipment artifact token named Stoneforged Blade. It has indestructible, \"Equipped creature gets +5/+5 and has double strike,\" and equip {0}.",
        ),
    ],
    ..oracle::NAHIRI_THE_LITHOMANCER
};

pub static EXTRA: &[&CardDef] = &[&KOR_SOLDIER, &STONEFORGED_BLADE];
