use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, exile_and_return_transformed, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Exile Liliana, Heretical Healer, then return her to the battlefield transformed under her owner's control. If you do, create a
/// 2/2 black Zombie creature token." (CR 712.11a, 608.2c): only if she came back, so of several of these abilities only the first
/// to resolve makes a Zombie (the ruling), and a token that is exiled does not return (CR 111.8).
fn transform_and_create_a_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let liliana = item.object;
    if !g.is_on_battlefield(liliana) {
        return Ok(());
    }
    let owner = g.obj(liliana).owner;
    exile_and_return_transformed(g, liliana, owner)?;
    g.end_sentence();
    let returned = g.became_all(liliana).into_iter().filter_map(|exiled| g.obj(exiled).became).any(|card| g.is_on_battlefield(card));
    if returned {
        tokens::create_zombies::<1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_nontoken_creature_you_control_dies),
        transform_and_create_a_zombie,
        "Whenever another nontoken creature you control dies, exile Liliana, Heretical Healer, then return her to the battlefield transformed under her owner's control. If you do, create a 2/2 black Zombie creature token.",
    )],
    back: Some(&BACK),
    ..oracle::LILIANA_HERETICAL_HEALER
};

/// "Target nonlegendary creature card with mana value X from your graveyard" (CR 115.1, 107.3a, 205.4).
fn nonlegendary_creature_card_with_mana_value_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if !q.chars(id).supertypes.legendary && targets::mana_value_is_x(q, id))
}

/// −8: "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

/// "Whenever a creature dies" (CR 603.10a), about the creature, from which "it" finds its card in the graveyard (CR 400.7e).
fn a_creature_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } => triggers::creature_dies(q, source, event).and(Fired::about(Target::Object(*old))),
        _ => None,
    }
}

/// "Return it to the battlefield under your control at the beginning of the next end step" (CR 603.7): about every card the
/// creature became (CR 731.3c), and set up even if it has left the graveyard by now (CR 603.7c).
fn schedule_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = item.subject.object().map(|creature| g.found_all_after_move(creature)).unwrap_or_default();
    delayed::at_next_end_step_about(g, item, 0, &cards);
    Ok(())
}

/// The cards, all together, under the ability's controller's control. One that has left the graveyard is a new object and a token is
/// gone (CR 400.7, 111.7): `put_all_onto_battlefield` moves neither.
fn return_it_under_your_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let entering: Vec<(ObjectId, PlayerId)> = g.event_objects(item).iter().map(|&card| (card, item.controller)).collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Liliana, Defiant Necromancer emblem",
    has_cost: false,
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, a_creature_dies),
        schedule_return,
        "Whenever a creature dies, return it to the battlefield under your control at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(return_it_under_your_control, "return it to the battlefield under your control at the beginning of the next end step.")],
    text: "Whenever a creature dies, return it to the battlefield under your control at the beginning of the next end step.",
    ..CardDef::BLANK
};

pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), effects::each_player_discards_a_card, "+2: Each player discards a card."),
        ability(
            loyalty_minus_x(),
            effects::return_first_target_to_battlefield,
            "\u{2212}X: Return target nonlegendary creature card with mana value X from your graveyard to the battlefield.",
        )
        .targets(&[target(nonlegendary_creature_card_with_mana_value_x)])
        .targets_after_x(),
        ability(
            loyalty(-8),
            emblem,
            "\u{2212}8: You get an emblem with \"Whenever a creature dies, return it to the battlefield under your control at the beginning of the next end step.\"",
        ),
    ],
    ..oracle::LILIANA_DEFIANT_NECROMANCER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE, &EMBLEM];
