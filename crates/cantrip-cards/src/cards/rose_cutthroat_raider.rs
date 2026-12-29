use cantrip_api::*;
use cantrip_mechanics::{battlefront, effects, lands, raid, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a Junk token for each opponent you attacked." (CR 508.1, 111.10t): the opponents a creature of yours was declared
/// attacking this turn, counted as the ability resolves; a planeswalker or battle attacked is not its controller.
fn create_a_junk_for_each_opponent_you_attacked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attacked = battlefront::opponents_attacked_this_turn(g, item.controller);
    tokens::create_by_rule(g, item.controller, &tokens::JUNK, attacked, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At end of combat on your turn, if you attacked this turn": only the active player attacks (CR 508.1), so the
        // condition, asked as the step begins and as this resolves (CR 603.4), holds on your turn alone.
        triggered(
            triggers::END_OF_COMBAT,
            create_a_junk_for_each_opponent_you_attacked,
            "Raid \u{2014} At end of combat on your turn, if you attacked this turn, create a Junk token for each opponent you attacked.",
        )
        .condition(raid::you_attacked_this_turn),
        // It triggers from a sacrifice, not from a mana ability or mana being added, so it uses the stack (CR 605.1b, 605.5).
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Junk) }>),
            effects::add_mana_of_kind::<{ Mana::R as u8 }, 1>,
            "Whenever you sacrifice a Junk, add {R}.",
        )
        .produces_mana(),
    ],
    ..oracle::ROSE_CUTTHROAT_RAIDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::JUNK];
