use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// −8: "You get an emblem with ... Then create three 8/8 blue Octopus creature tokens." (CR 114.2, 111.1): the emblem is there as the
/// tokens enter, so it triggers for each of them (the ruling).
fn emblem_and_octopuses(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::OCTOPUS, 3)?;
    Ok(())
}

static FIGHT: Question = Question::new("Fight", "have the creature that entered fight the target?", "Chosen as the ability resolves", "Fight", "Don't");

/// "You may have it fight target creature" (CR 701.14a-b, 608.2d): the creature that entered fights the target if both are still
/// creatures on the battlefield; the choice is made as the ability resolves.
fn may_have_it_fight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(creature), Some(prey)) = (item.subject.object(), targets::object(g, item, 0)) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&FIGHT))? {
        g.fight(creature, prey);
    }
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Kiora, Master of the Depths emblem",
    has_cost: false,
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ENTERS,
        may_have_it_fight,
        "Whenever a creature you control enters, you may have it fight target creature.",
    )
    .targets(&[targets::CREATURE])],
    text: "Whenever a creature you control enters, you may have it fight target creature.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::untap_targets, "+1: Untap up to one target creature and up to one target land.")
            .targets(&[targets::CREATURE.optional(), targets::LAND.optional()]),
        ability(
            loyalty(-2),
            library::reveal_four_and_take_a_creature_and_or_a_land,
            "\u{2212}2: Reveal the top four cards of your library. You may put a creature card and/or a land card from among them into your hand. Put the rest into your graveyard.",
        ),
        ability(
            loyalty(-8),
            emblem_and_octopuses,
            "\u{2212}8: You get an emblem with \"Whenever a creature you control enters, you may have it fight target creature.\" Then create three 8/8 blue Octopus creature tokens.",
        ),
    ],
    ..oracle::KIORA_MASTER_OF_THE_DEPTHS
};

pub static EXTRA: &[&CardDef] = &[&tokens::OCTOPUS, &EMBLEM];
