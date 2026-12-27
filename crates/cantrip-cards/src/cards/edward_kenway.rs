use cantrip_api::*;
use cantrip_mechanics::{lands, library, tokens, triggers};
use cantrip_oracle as oracle;

/// "Each tapped Assassin, Pirate, and/or Vehicle you control": each such permanent once, whichever of the three it is, counted as
/// this resolves. The two creature types are read through the words of Kenway's text (CR 612.2); Vehicle is an artifact type.
fn create_a_treasure_for_each_tapped_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let kinds = [words.subtype(Subtype::Assassin), words.subtype(Subtype::Pirate), Subtype::Vehicle];
    let count = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.obj(id).tapped && kinds.iter().any(|&kind| g.chars(id).has_subtype(kind)))
        .count();
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, count as u32, false)?;
    Ok(())
}

/// "Look at the top card of that player's library, then exile it face down. You may play that card for as long as it remains
/// exiled." (CR 406.3, 601.3): the damaged player is the trigger's subject. Its costs are paid as usual.
fn exile_that_players_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        let grant = PlayGrant { lands: true, ..PlayGrant::CAST };
        library::exile_top_face_down_may_look_and_play(g, player, 1, item.controller, grant);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            create_a_treasure_for_each_tapped_one,
            "At the beginning of your end step, create a Treasure token for each tapped Assassin, Pirate, and/or Vehicle you control.",
        ),
        triggered(
            when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Vehicle) }>),
            exile_that_players_top_card,
            "Whenever a Vehicle you control deals combat damage to a player, look at the top card of that player's library, then exile it face down. You may play that card for as long as it remains exiled.",
        ),
    ],
    ..oracle::EDWARD_KENWAY
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
