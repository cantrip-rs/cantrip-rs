use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, triggers};
use cantrip_oracle as oracle;

/// "{T}: Target player exiles a card from their graveyard." (CR 608.2b, 608.2d, 701.13a): the target player chooses exactly one
/// card of their own graveyard, if they have one, and it is exiled. Nothing is exiled if the target is no longer legal (CR 608.2b).
/// The exile is not linked to this creature - no later ability returns it.
fn target_player_exiles_a_card_from_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let graveyard = g.state().graveyard_cards(player).collect();
    let chosen = choose::select(g, player, item.object, Purpose::Exile, graveyard, select::cards(select::exactly(1)))?;
    g.exile_all(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, target_player_exiles_a_card_from_graveyard, "{T}: Target player exiles a card from their graveyard.")
            .targets(&[targets::PLAYER]),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Black as u8 }>),
            effects::may_untap_this_if_tapped,
            "Whenever you cast a black spell, you may untap this creature.",
        ),
    ],
    ..oracle::MERROW_BONEGNAWER
};
