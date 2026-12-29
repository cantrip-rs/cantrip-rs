use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of it, except it isn't legendary." (CR 707.2, 707.9b): the spell is copied as it is, or as it last was
/// on the stack: countered in response, it is copied all the same (CR 608.2h).
fn copy_not_legendary(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let values = g.copiable_values(item.object).nonlegendary();
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

fn you_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CAST_THIS_SPELL,
            copy_not_legendary,
            "When you cast this spell, create a token that's a copy of it, except it isn't legendary.",
        ),
        mana_ability(
            TAP,
            add(Mana::C).only_for(ManaRestriction::ARTIFACT_SPELLS_OR_ABILITIES),
            "{T}: Add {C}. Spend this mana only to cast an artifact spell or activate an ability of an artifact.",
        ),
        triggered(
            triggers::YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND,
            you_investigate,
            "Paradox \u{2014} Whenever you cast a spell from anywhere other than your hand, investigate.",
        ),
    ],
    ..oracle::OSGOOD_OPERATION_DOUBLE
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
