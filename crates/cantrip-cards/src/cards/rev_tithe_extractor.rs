use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a Treasure token, then look at the top card of that player's library and exile it face down. You may cast that card for
/// as long as it remains exiled" (CR 111.10a, 401.2, 406.3, 601.3): the player the batch damaged is the trigger's subject; the
/// Treasure comes first, then the top card leaves face down for Rev's controller alone to look at and cast (CR 406.3a).
fn treasure_and_exile_top_of_that_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 1, false)?;
    let Target::Player(player) = item.subject else { return Ok(()) };
    let top = cantrip_mechanics::top_of_library(g, player, 1);
    library::exile_face_down_may_look_and_play(g, &top, item.controller, PlayGrant::CAST);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Target creature gains deathtouch until end of turn" (CR 702.2b, 611.2a): the target is the ability's first target; nothing if
        // it is no longer a legal target as the ability resolves (CR 608.2b).
        triggered(
            triggers::YOU_ATTACK,
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch]).0 }>,
            "Whenever you attack, target creature gains deathtouch until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            treasure_and_exile_top_of_that_library,
            "Whenever one or more creatures you control deal combat damage to a player, create a Treasure token, then look at the top card of that player's library and exile it face down. You may cast that card for as long as it remains exiled.",
        )
        .sums_per_subject(),
    ],
    ..oracle::REV_TITHE_EXTRACTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
