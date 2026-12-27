use cantrip_api::*;
use cantrip_mechanics::{
    cast_from_your_graveyard, effects, exile_this_then_return_it_front_face_up, exile_this_then_return_it_transformed_under_its_owners_control, history,
    replacements, targets, tokens, triggers,
};
use cantrip_oracle as oracle;

/// "Urabrask deals 1 damage to target opponent. Add {R}." (CR 605.1b, 120.3): it has a target, so it is no mana ability and uses the stack
/// (the 2023-04-14 ruling); with the opponent an illegal target there is neither damage nor mana (CR 608.2b).
fn one_damage_then_add_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage(item.object, g.state().target(item, 0), 1);
    g.end_sentence();
    g.add_mana(item.controller, Mana::R, 1);
    Ok(())
}

/// "Only if you've cast three or more instant and/or sorcery spells this turn" (CR 602.5b): spells that were countered count, copies
/// that were not cast do not (the 2023-04-14 ruling).
fn three_or_more_instants_and_sorceries_cast(q: &dyn Query, asker: &Asker) -> bool {
    history::instants_and_sorceries_cast_this_turn(q, asker.controller) >= 3
}

fn three_damage_to_the_opponent_and_their_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_each_creature_its_player_controls(g, item, 3);
    Ok(())
}

/// "Until end of turn, you may cast instant and sorcery spells from any graveyard. ..." (CR 611.2a, 601.3): the permission is the Saga's
/// controller's for the turn and does not depend on the Saga, which this exiles.
fn cast_from_any_graveyard_then_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    cast_from_your_graveyard::until_end_of_turn_by_the_first_lasting_way(g, item)?;
    g.end_sentence();
    exile_this_then_return_it_front_face_up(g, item)
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        chapter(1, three_damage_to_the_opponent_and_their_creatures, "I \u{2014} This Saga deals 3 damage to target opponent and each creature they control.")
            .targets(&[targets::OPPONENT]),
        chapter(2, tokens::create_three_treasures, "II \u{2014} Create three Treasure tokens."),
        chapter(
            3,
            cast_from_any_graveyard_then_return,
            "III \u{2014} Until end of turn, you may cast instant and sorcery spells from any graveyard. If a spell cast this way would be put into a graveyard, exile it instead. Exile this Saga, then return it to the battlefield (front face up).",
        ),
    ],
    lasting_ways: &[GrantedWay {
        text: "Until end of turn, you may cast instant and sorcery spells from any graveyard.",
        cost: cast_from_your_graveyard::instant_or_sorcery_card,
        any_graveyard: true,
        permission: true,
        spell_replacement: Some(0),
        ..GrantedWay::CAST
    }],
    granted_replacements: &[replacements::SPELL_EXILED_INSTEAD_OF_A_GRAVEYARD],
    ..oracle::THE_GREAT_WORK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            one_damage_then_add_red,
            "Whenever you cast an instant or sorcery spell, Urabrask deals 1 damage to target opponent. Add {R}.",
        )
        .targets(&[targets::OPPONENT]),
        ability(
            cost("{R}"),
            exile_this_then_return_it_transformed_under_its_owners_control,
            "{R}: Exile Urabrask, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery and only if you've cast three or more instant and/or sorcery spells this turn.",
        )
        .condition(three_or_more_instants_and_sorceries_cast)
        .sorcery_speed(),
    ],
    back: Some(&BACK),
    ..oracle::URABRASK
};
pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
