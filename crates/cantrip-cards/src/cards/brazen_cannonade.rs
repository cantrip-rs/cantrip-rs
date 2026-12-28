use cantrip_api::*;
use cantrip_mechanics::{effects, library, raid, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of your library. Until end of combat on your next turn, you may play that card." (CR 406.3, 305.1, 500.5a,
/// 601.3): exiled face up, a land among what may be played under the ordinary land-play rules; one not played stays in exile.
fn exile_the_top_card_and_play_it_until_next_combat_ends(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let grant = PlayGrant { lands: true, expiry: Expiry::EndOfCombatOnYourNextTurn, ..PlayGrant::CAST };
    library::exile_top_may_play(g, item.controller, 1, item.controller, grant);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::attacking_creature_you_control_dies),
            effects::damage_each_opponent_n::<2>,
            "Whenever an attacking creature you control dies, this enchantment deals 2 damage to each opponent.",
        ),
        triggered(
            triggers::EACH_OF_YOUR_POSTCOMBAT_MAIN_PHASES,
            exile_the_top_card_and_play_it_until_next_combat_ends,
            "Raid \u{2014} At the beginning of each of your postcombat main phases, if you attacked this turn, exile the top card of your library. Until end of combat on your next turn, you may play that card.",
        )
        .condition(raid::you_attacked_this_turn),
    ],
    ..oracle::BRAZEN_CANNONADE
};
