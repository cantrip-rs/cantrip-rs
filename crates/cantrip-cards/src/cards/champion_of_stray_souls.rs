use cantrip_api::*;
use cantrip_mechanics::{effects, targets::{self, filters}};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Sacrifice X other creatures": X is announced, and the X creature cards are chosen after it (CR 601.2b-c).
        ability(
            cost("{3}{B}{B}").and(TAP).and(measured(&pay::chosen::SACRIFICE, filters::another_creature)),
            effects::return_targets_to_battlefield,
            "{3}{B}{B}, {T}, Sacrifice X other creatures: Return X target creature cards from your graveyard to the battlefield.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.counted()])
        .targets_after_x(),
        ability(
            cost("{5}{B}{B}"),
            effects::put_this_on_top_of_library,
            "{5}{B}{B}: Put this card from your graveyard on top of your library.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::CHAMPION_OF_STRAY_SOULS
};
