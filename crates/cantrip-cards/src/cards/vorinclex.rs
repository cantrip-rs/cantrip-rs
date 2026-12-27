use cantrip_api::*;
use cantrip_mechanics::{
    choose, effects, exile_this_then_return_it_front_face_up, exile_this_then_return_it_transformed_under_its_owners_control, fight, library, select, targets,
    triggers,
};
use cantrip_oracle as oracle;

/// "Search your library for up to two Forest cards, reveal them, put them into your hand, then shuffle" (CR 701.23): cards with the land
/// type Forest, not only ones named Forest (the 2023-04-14 ruling).
fn search_for_up_to_two_forests(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::forest_cards(select::up_to(2)), true)?;
    Ok(())
}

/// "Mill ten cards. Put up to two creature cards from among the milled cards onto the battlefield." (CR 701.17a, 608.2d): the milled
/// cards are found wherever a replacement effect sent them (CR 701.17c), and the two enter together.
fn mill_ten_then_put_up_to_two_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let milled = g.mill(you, 10);
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, milled, select::creature_cards(select::up_to(2)))?;
    let entering: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

/// "Until end of turn, creatures you control gain '{1}: This creature fights target creature you don't control.'" (CR 611.2c, 613.1f):
/// the creatures you control as this resolves, so not Vorinclex as it comes back (the 2023-04-14 ruling). Each is the source of the
/// ability it gains, which fights that creature.
fn creatures_gain_a_fight_then_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        }
    });
    g.end_sentence();
    exile_this_then_return_it_front_face_up(g, item)
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            mill_ten_then_put_up_to_two_creatures,
            "I \u{2014} Mill ten cards. Put up to two creature cards from among the milled cards onto the battlefield.",
        ),
        chapter(2, effects::distribute_plus_one_counters, "II \u{2014} Distribute seven +1/+1 counters among any number of target creatures you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL.between(0, TargetSpec::ANY_NUMBER)])
            .divide(Divide { total: 7, reads: None }),
        chapter(
            3,
            creatures_gain_a_fight_then_return,
            "III \u{2014} Until end of turn, creatures you control gain \"{1}: This creature fights target creature you don't control.\" Exile this Saga, then return it to the battlefield (front face up).",
        ),
    ],
    delayed: &[ability(cost("{1}"), fight::this_fights_first_target, "{1}: This creature fights target creature you don't control.")
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL])],
    ..oracle::THE_GRAND_EVOLUTION
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            search_for_up_to_two_forests,
            "When Vorinclex enters, search your library for up to two Forest cards, reveal them, put them into your hand, then shuffle.",
        ),
        ability(
            cost("{6}{G}{G}"),
            exile_this_then_return_it_transformed_under_its_owners_control,
            "{6}{G}{G}: Exile Vorinclex, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    back: Some(&BACK),
    ..oracle::VORINCLEX
};
