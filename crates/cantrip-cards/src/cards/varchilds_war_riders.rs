use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, rampage};
use cantrip_oracle as oracle;

/// The 1/1 red Survivor creature token an opponent creates (CR 111.4).
pub static SURVIVOR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Survivor)
};

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Trample]),
    abilities: &[
        cumulative_upkeep!(
            Payment::AnOpponentCreates(&SURVIVOR),
            "Cumulative upkeep—Have an opponent create a 1/1 red Survivor creature token. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        rampage::trigger::<1>("rampage 1 (Whenever this creature becomes blocked, it gets +1/+1 until end of turn for each creature blocking it beyond the first.)"),
    ],
    ..oracle::VARCHILDS_WAR_RIDERS
};

pub static EXTRA: &[&CardDef] = &[&SURVIVOR];
