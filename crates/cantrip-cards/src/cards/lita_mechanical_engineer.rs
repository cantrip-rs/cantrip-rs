use cantrip_api::*;
use cantrip_mechanics::{crew, tokens, triggers};
use cantrip_oracle as oracle;

/// The 5/5 colorless Vehicle artifact token named Zeppelin, with flying and crew 3 (CR 111.4, 301.7, 702.122).
static ZEPPELIN: CardDef = CardDef {
    name: "Zeppelin",
    types: TypeSet::of(&[CardType::Artifact]),
    subtypes: SubtypeSet::of(&[Subtype::Vehicle]),
    has_cost: false,
    power: Some(5),
    toughness: Some(5),
    keywords: Keywords::of(&[Keyword::Flying]),
    abilities: &[crew::crew(3, "Crew 3 (Tap any number of creatures you control with total power 3 or more: This token becomes an artifact creature until end of turn.)")],
    text: "Flying\nCrew 3",
    ..CardDef::BLANK
};

/// "Untap each other artifact creature you control." (CR 701.26b): all at once.
fn untap_other_artifact_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature) && g.chars(id).is(CardType::Artifact))
        .collect();
    g.untap_together(&creatures);
    Ok(())
}

fn a_zeppelin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ZEPPELIN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_END_STEP, untap_other_artifact_creatures, "At the beginning of your end step, untap each other artifact creature you control."),
        ability(
            cost("{3}{W}").and(TAP),
            a_zeppelin,
            "{3}{W}, {T}: Create a 5/5 colorless Vehicle artifact token named Zeppelin with flying and crew 3.",
        ),
    ],
    ..oracle::LITA_MECHANICAL_ENGINEER
};

pub static EXTRA: &[&CardDef] = &[&ZEPPELIN];
