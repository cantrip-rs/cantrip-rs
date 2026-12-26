use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "+1: Untap target land you control. Until your next turn, it becomes a 5/5 Elemental creature with haste. It's still a land." (CR
/// 701.26b, 611.2a, 613.1d, 613.1f, 613.4b)
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    g.untap(land);
    g.end_sentence();
    let animation = Animation {
        power: 5,
        toughness: 5,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[g.words(item.object).subtype(Subtype::Elemental)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Haste]),
        ability: None,
    };
    animate(g, item.object, land, &animation, Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Nissa, Vital Force emblem",
    has_cost: false,
    abilities: &[triggered(triggers::LANDFALL, effects::may_draw_a_card, "Whenever a land you control enters, you may draw a card.")],
    text: "Whenever a land you control enters, you may draw a card.",
    ..CardDef::BLANK
};

fn minus_six(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), plus_one, "+1: Untap target land you control. Until your next turn, it becomes a 5/5 Elemental creature with haste. It's still a land.")
            .targets(&[targets::LAND_YOU_CONTROL]),
        ability(loyalty(-3), effects::return_first_target_to_hand, "\u{2212}3: Return target permanent card from your graveyard to your hand.")
            .targets(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD]),
        ability(loyalty(-6), minus_six, "\u{2212}6: You get an emblem with \"Whenever a land you control enters, you may draw a card.\""),
    ],
    ..oracle::NISSA_VITAL_FORCE
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
