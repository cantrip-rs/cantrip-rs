use cantrip_api::*;
use cantrip_mechanics::{combat, delayed, effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Create a tapped and attacking token that's a copy of another target Villain you control, except it isn't legendary and it's
/// an Illusion in addition to its other types. Sacrifice that token at the beginning of the next end step." (CR 508.4, 707.9b,
/// 205.3d, 603.7c): its controller chooses what the token attacks, and the copy takes the exceptions as part of what it is.
fn create_an_illusion_of_the_villain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(villain) = targets::object(g, item, 0) else { return Ok(()) };
    let illusion = g.words(item.object).subtype(Subtype::Illusion);
    let copy = g.copiable_values(villain).nonlegendary().with_subtype(illusion);
    let tokens = combat::create_copies_tapped_and_attacking(g, item, &[copy])?;
    g.end_sentence();
    delayed::at_next_end_step_about(g, item, 0, &tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            create_an_illusion_of_the_villain,
            "Whenever Loki attacks, create a tapped and attacking token that's a copy of another target Villain you control, except it isn't legendary and it's an Illusion in addition to its other types. Sacrifice that token at the beginning of the next end step.",
        )
        .targets(&[target(targets::another_permanent_of_subtype_you_control::<{ lands::sub(Subtype::Villain) }>)]),
        triggered(
            when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Villain) }>),
            effects::draw_a_card,
            "Whenever one or more Villains you control deal combat damage to a player, draw a card.",
        )
        .sums_per_subject(),
    ],
    delayed: &[delayed_trigger(delayed::sacrifice_created, "Sacrifice that token at the beginning of the next end step.")],
    ..oracle::LOKI_THE_DECEIVER
};
