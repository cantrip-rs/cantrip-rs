use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers, your_turn};
use cantrip_oracle as oracle;

/// "When this enchantment enters, create X 2/2 white Astartes Warrior creature tokens with vigilance." (CR 107.3m): X is the value it was
/// cast with, 0 if it wasn't cast.
fn create_what_it_was_cast_for(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).x;
    tokens::create(g, item.controller, &tokens::ASTARTES_WARRIOR, x)?;
    Ok(())
}

/// "Create X ..." of the activated ability: the X announced for its cost, another X than the enchantment's (CR 107.3i, the ruling).
fn create_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ASTARTES_WARRIOR, item.x)?;
    Ok(())
}

/// "Activate only if you control no creatures and only during your turn." (CR 602.5b)
fn no_creatures_on_your_turn(q: &dyn Query, asker: &Asker) -> bool {
    your_turn(q, asker) && statics::you_control_no_card_type::<{ CardType::Creature as u8 }, false>(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_what_it_was_cast_for,
            "When this enchantment enters, create X 2/2 white Astartes Warrior creature tokens with vigilance.",
        ),
        ability(
            cost("{X}{2}{W}").and(EXILE_THIS),
            create_x,
            "{X}{2}{W}, Exile this enchantment: Create X 2/2 white Astartes Warrior creature tokens with vigilance. Activate only if you control no creatures and only during your turn.",
        )
        .condition(no_creatures_on_your_turn),
    ],
    ..oracle::DEFENDERS_OF_HUMANITY
};

pub static EXTRA: &[&CardDef] = &[&tokens::ASTARTES_WARRIOR];
