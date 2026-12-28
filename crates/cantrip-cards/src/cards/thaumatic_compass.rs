use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers, you_control_at_least_n_lands};
use cantrip_oracle as oracle;

fn attacking_creature_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id) && q.chars(id).is(CardType::Creature) && q.is_attacking(id) && q.controller(id) != asker.controller)
}

/// "Untap target attacking creature an opponent controls and remove it from combat." (CR 701.26b, 506.4).
fn untap_and_remove_from_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.untap(creature);
        g.remove_from_combat(creature);
    });
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(TAP, untap_and_remove_from_combat, "{T}: Untap target attacking creature an opponent controls and remove it from combat.")
            .targets(&[target(attacking_creature_an_opponent_controls)]),
    ],
    ..oracle::SPIRES_OF_ORAZCA
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{3}, {T}"),
            |g, item| lands::search_basic_land_to_hand(g, item.controller, item.object),
            "{3}, {T}: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            effects::transform_self,
            "At the beginning of your end step, if you control seven or more lands, transform this artifact.",
        )
        .condition(you_control_at_least_n_lands::<7>),
    ],
    back: Some(&BACK),
    ..oracle::THAUMATIC_COMPASS
};
