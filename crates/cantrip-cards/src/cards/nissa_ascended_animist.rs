use cantrip_api::*;
use cantrip_mechanics::compleated::COMPLEATED;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, targets, tokens};
use cantrip_oracle as oracle;

/// The green Phyrexian Horror creature token, whose size its maker gives.
pub static PHYREXIAN_HORROR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Phyrexian Horror)
};

/// "+1: Create an X/X green Phyrexian Horror creature token, where X is Nissa's loyalty." (CR 608.2h): her loyalty as this resolves,
/// the counter just paid included, or as it last was if she has left; the token keeps that size (the rulings).
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).counters(CounterKind::Loyalty);
    tokens::create_sized(g, item.object, item.controller, &PHYREXIAN_HORROR, (x, x), 1)?;
    Ok(())
}

/// "−7: Until end of turn, creatures you control get +1/+1 for each Forest you control and gain trample." (CR 611.2c, 608.2h): the
/// creatures and the number of Forests are those of its resolution (the rulings).
fn minus_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let forest = g.words(item.object).subtype(Subtype::Forest);
    let forests = permanents_with_subtype_you_control(g, item.controller, forest) as i32;
    effects::pump_and_trample_creatures_you_control(g, item, forests, forests);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    replacements: &[COMPLEATED],
    abilities: &[
        ability(loyalty(1), plus_one, "+1: Create an X/X green Phyrexian Horror creature token, where X is Nissa's loyalty."),
        ability(loyalty(-1), effects::destroy_first_target, "\u{2212}1: Destroy target artifact or enchantment.").targets(&[targets::ARTIFACT_OR_ENCHANTMENT]),
        ability(loyalty(-7), minus_seven, "\u{2212}7: Until end of turn, creatures you control get +1/+1 for each Forest you control and gain trample."),
    ],
    ..oracle::NISSA_ASCENDED_ANIMIST
};

pub static EXTRA: &[&CardDef] = &[&PHYREXIAN_HORROR];
