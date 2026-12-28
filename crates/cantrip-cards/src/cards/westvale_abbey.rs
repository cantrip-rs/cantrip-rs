use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 white and black Human Cleric creature token." (CR 111.1).
fn create_a_cleric(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WHITE_BLACK_HUMAN_CLERIC, 1)?;
    Ok(())
}

/// "Transform this land, then untap it." (CR 701.27a, 701.27g, 608.2c): the same object transforms (nothing if it has transformed
/// since the ability was activated, or left the battlefield), and then it is untapped.
fn transform_then_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::transform_self(g, item)?;
    g.end_sentence();
    g.untap(item.object);
    Ok(())
}

pub static BACK: CardDef = CardDef { ..oracle::ORMENDAHL_PROFANE_PRINCE };

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{5}, {T}").and(life(1)), create_a_cleric, "{5}, {T}, Pay 1 life: Create a 1/1 white and black Human Cleric creature token."),
        ability(
            cost("{5}, {T}").and(sacrifice(5, targets::filters::creature)),
            transform_then_untap,
            "{5}, {T}, Sacrifice five creatures: Transform this land, then untap it.",
        ),
    ],
    back: Some(&BACK),
    ..oracle::WESTVALE_ABBEY
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLACK_HUMAN_CLERIC];
