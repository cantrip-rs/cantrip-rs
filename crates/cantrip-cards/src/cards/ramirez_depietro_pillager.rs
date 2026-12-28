use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "When Ramirez DePietro enters, you lose 2 life and create two Treasure tokens" (CR 119.3, 111.10).
fn lose_two_life_and_create_two_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 2);
    tokens::create_two_treasures(g, item)
}

/// "Exile the top card of that player's library. You may cast that card for as long as it remains exiled" (CR 406.3, 601.2,
/// 611.2b): the card is exiled face up, and its controller may cast it for as long as it stays in exile (no expiry). A library
/// with no card exiles nothing.
fn exile_top_card_of_that_player_you_may_cast_while_exiled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(whose) = item.subject else { return Ok(()) };
    for card in top_of_library(g, whose, 1) {
        let exiled = g.exile(card);
        if g.obj(exiled).zone.is(ZoneKind::Exile) {
            g.allow_play(exiled, item.controller, PlayGrant { expiry: Expiry::Never, ..PlayGrant::CAST });
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            lose_two_life_and_create_two_treasures,
            "When Ramirez DePietro enters, you lose 2 life and create two Treasure tokens.",
        ),
        triggered(
            when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Pirate) }>),
            exile_top_card_of_that_player_you_may_cast_while_exiled,
            "Whenever one or more Pirates you control deal combat damage to a player, exile the top card of that player's library. You may cast that card for as long as it remains exiled.",
        )
        .sums_per_subject(),
    ],
    ..oracle::RAMIREZ_DEPIETRO_PILLAGER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
