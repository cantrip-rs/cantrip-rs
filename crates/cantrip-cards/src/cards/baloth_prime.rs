use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, tokens, triggers};
use cantrip_oracle as oracle;

fn wake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let beast = g.card_id(&tokens::BEAST_4_4);
    g.create_tokens(beast, item.controller, 1, true)?;
    g.untap(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped_with_counters::<{ CounterKind::Stun as usize }, 6>),
    abilities: &[
        triggered(triggers::YOU_SACRIFICE_A_LAND, wake, "Whenever you sacrifice a land, create a tapped 4/4 green Beast creature token and untap this creature."),
        ability(cost("{4}").and(sacrifice(1, targets::filters::land)), |g, item| effects::gain_life(g, item, 2), "{4}, Sacrifice a land: You gain 2 life."),
    ],
    ..oracle::BALOTH_PRIME
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_4_4];
