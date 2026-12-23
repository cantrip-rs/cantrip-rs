use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 1/1 green and white Elf Warrior creature token of Rhys's first ability (CR 111.1, 111.4). No printed card on main makes this
/// token, and tokens::ELF_WARRIOR is green only, so it is defined here and listed in EXTRA.
static ELF_WARRIOR_GREEN_AND_WHITE: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Green).0 | ColorSet::of(Color::White).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Elf Warrior)
};

/// "{2}{G/W}, {T}: Create a 1/1 green and white Elf Warrior creature token." (CR 111.1).
fn create_a_green_and_white_elf_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ELF_WARRIOR_GREEN_AND_WHITE, 1)?;
    Ok(())
}

/// "{4}{G/W}{G/W}, {T}: For each creature token you control, create a token that's a copy of that creature." The creature tokens are
/// found once, as the ability resolves (CR 608.2c), so a copy made by this ability is not counted; each copy takes the copiable values
/// of its token (CR 707.2), and the copies enter together (CR 701.7a, 603.2c). A non-creature token, such as a Clue, is not copied.
fn copy_each_creature_token_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let tokens: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&t| g.obj(t).token && g.chars(t).is(CardType::Creature)).collect();
    let copies: Vec<(Copiable, PlayerId)> = tokens.into_iter().map(|t| (g.copiable_values(t), you)).collect();
    g.create_token_copies_together(&copies)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{G/W}").and(TAP), create_a_green_and_white_elf_warrior, "{2}{G/W}, {T}: Create a 1/1 green and white Elf Warrior creature token."),
        ability(
            cost("{4}{G/W}{G/W}").and(TAP),
            copy_each_creature_token_you_control,
            "{4}{G/W}{G/W}, {T}: For each creature token you control, create a token that's a copy of that creature.",
        ),
    ],
    ..oracle::RHYS_THE_REDEEMED
};

pub static EXTRA: &[&CardDef] = &[&ELF_WARRIOR_GREEN_AND_WHITE];
