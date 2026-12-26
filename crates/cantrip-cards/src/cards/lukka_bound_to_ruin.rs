use cantrip_api::*;
use cantrip_mechanics::{compleated, effects, greatest_power, targets, tokens};
use cantrip_oracle as oracle;

/// The 3/3 green Phyrexian Beast creature token with toxic 1 (CR 702.164a).
static PHYREXIAN_BEAST: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    toxic: 1,
    text: "Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)",
    ..token!(Phyrexian Beast)
};

/// +1: "Add {R}{G}. Spend this mana only to cast creature spells or activate abilities of creatures." (CR 106.6): a loyalty
/// ability uses the stack though it adds mana (CR 605.1a).
fn add_mana_for_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for mana in [Mana::R, Mana::G] {
        g.add_restricted_mana(item.controller, mana, 1, ManaRestriction::CREATURE_SPELLS_OR_ABILITIES_OF_CREATURES);
    }
    Ok(())
}

/// −1: "Create a 3/3 green Phyrexian Beast creature token with toxic 1." (CR 111.1.)
fn create_a_beast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &PHYREXIAN_BEAST, 1)?;
    Ok(())
}

/// "X is the greatest power among creatures you control as you activate this ability" (CR 601.2d, 602.2b): fixed then, however the
/// creatures change before it resolves; 0 if every power is negative or there is no creature (CR 107.1b).
fn greatest_power_among_your_creatures(q: &dyn Query, asker: &Asker, _: u32) -> u32 {
    greatest_power::among_creatures_you_control(q, asker.controller).max(0) as u32
}

pub static CARD: CardDef = CardDef {
    replacements: &[compleated::COMPLEATED],
    abilities: &[
        ability(
            loyalty(1),
            add_mana_for_creatures,
            "+1: Add {R}{G}. Spend this mana only to cast creature spells or activate abilities of creatures.",
        )
        .produces_mana(),
        ability(loyalty(-1), create_a_beast, "\u{2212}1: Create a 3/3 green Phyrexian Beast creature token with toxic 1."),
        ability(
            loyalty(-4),
            effects::damage_divided_among_targets,
            "\u{2212}4: Lukka deals X damage divided as you choose among any number of target creatures and/or planeswalkers, where X is the greatest power among creatures you control as you activate this ability.",
        )
        .targets(&[targets::CREATURE_OR_PLANESWALKER.between(0, TargetSpec::ANY_NUMBER)])
        .divide(Divide { total: TargetSpec::COUNTED, reads: Some(greatest_power_among_your_creatures) }),
    ],
    ..oracle::LUKKA_BOUND_TO_RUIN
};

pub static EXTRA: &[&CardDef] = &[&PHYREXIAN_BEAST];
