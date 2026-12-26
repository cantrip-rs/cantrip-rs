use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, tokens};
use cantrip_oracle as oracle;

/// "Look at the top two cards of your library. Put one of them into your hand and the other on the bottom of your library."
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_two_take_one_other_on_bottom(g, item.controller, item.object)?;
    Ok(())
}

/// "You get an emblem with 'You may activate loyalty abilities of planeswalkers you control on any player's turn any time you could
/// cast an instant.'" (CR 114.1, 606.3): the permission is the emblem's, for as long as the game lasts; each planeswalker still
/// activates only one loyalty ability a turn.
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(emblem) = tokens::create_emblem(g, item.controller, &EMBLEM) {
        g.add_effect(emblem, emblem, EffectKind::InstantLoyalty(None), Duration::Indefinite);
    }
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Teferi, Temporal Archmage emblem",
    has_cost: false,
    text: "You may activate loyalty abilities of planeswalkers you control on any player's turn any time you could cast an instant.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            plus_one,
            "+1: Look at the top two cards of your library. Put one of them into your hand and the other on the bottom of your library.",
        ),
        ability(loyalty(-1), effects::untap_targets, "\u{2212}1: Untap up to four target permanents.").targets(&[targets::PERMANENT.between(0, 4)]),
        ability(
            loyalty(-10),
            emblem,
            "\u{2212}10: You get an emblem with \"You may activate loyalty abilities of planeswalkers you control on any player's turn any time you could cast an instant.\"",
        ),
    ],
    ..oracle::TEFERI_TEMPORAL_ARCHMAGE
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
