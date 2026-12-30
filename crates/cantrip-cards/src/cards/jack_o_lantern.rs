use cantrip_api::*;
use cantrip_mechanics::{exile_target, targets};
use cantrip_oracle as oracle;

/// "Exile up to one target card from a graveyard. Draw a card." The card is drawn whether or not a target was chosen; if the one chosen
/// became illegal the ability does not resolve at all (CR 608.2b).
fn exile_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_target(g, item, 0);
    g.end_sentence();
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}").and(TAP).and(SACRIFICE_THIS),
            exile_and_draw,
            "{1}, {T}, Sacrifice this artifact: Exile up to one target card from a graveyard. Draw a card.",
        )
        .targets(&[targets::CARD_IN_A_GRAVEYARD.optional()]),
        // A mana ability all the same (CR 605.1a), which functions only in its owner's graveyard (CR 113.6m).
        mana_ability(cost("{1}").and(EXILE_THIS), add_any_color(1), "{1}, Exile this card from your graveyard: Add one mana of any color.")
            .from(ZoneKind::Graveyard),
    ],
    ..oracle::JACK_O_LANTERN
};
