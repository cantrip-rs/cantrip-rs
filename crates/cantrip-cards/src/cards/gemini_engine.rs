use cantrip_api::*;
use cantrip_mechanics::{delayed, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, create a colorless Construct artifact creature token named Twin that's attacking. ... Sacrifice the
/// token at end of combat." (CR 508.4, 603.7): Twin enters untapped, attacking what its controller chooses. Its power and toughness are
/// this creature's as the ability resolves, or as it last was on the battlefield (CR 608.2h), and do not change with it later.
fn create_an_attacking_twin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let size = (targets::power_or_last_known(g, item.object), g.chars(item.object).toughness.unwrap_or(0));
    let twin = tokens::sized_values(g, item.object, &TWIN, size);
    let made = g.create_token_copies_attacking(twin, item.controller, 1, false, None)?;
    delayed::at_end_of_combat_about(g, item, 0, &made);
    Ok(())
}

/// Twin, a colorless Construct artifact creature token (CR 111.4). It has the size it is made with (`tokens::sized_values`).
pub static TWIN: CardDef = CardDef {
    name: "Twin",
    has_cost: false,
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Construct]),
    power: Some(0),
    toughness: Some(0),
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        create_an_attacking_twin,
        "Whenever this creature attacks, create a colorless Construct artifact creature token named Twin that's attacking. Its power is equal to this creature's power and its toughness is equal to this creature's toughness. Sacrifice the token at end of combat.",
    )],
    delayed: &[delayed_trigger(delayed::sacrifice_created, "Sacrifice the token at end of combat.")],
    ..oracle::GEMINI_ENGINE
};

pub static EXTRA: &[&CardDef] = &[&TWIN];
