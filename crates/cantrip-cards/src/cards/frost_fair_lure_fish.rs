use cantrip_api::*;
use cantrip_mechanics::{foretell, lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

fn create_fish_and_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::FISH, 2)?;
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 2, true)?;
    Ok(())
}

/// "Fish you control ... can't be blocked by Humans." (CR 509.1b): both types are read through this card's own text (CR 612.2).
fn your_fish_cant_be_blocked_by_humans(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    q.controller(attacker) != q.controller(source)
        || !q.chars(attacker).has_subtype(q.words(source).subtype(Subtype::Fish))
        || !q.chars(blocker).has_subtype(q.words(source).subtype(Subtype::Human))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, create_fish_and_treasures, "When this creature enters, create two 1/1 blue Fish creature tokens and create two tapped Treasure tokens."),
        foretell::ABILITY,
    ],
    statics: &[static_ability(Layer::Ability, statics::your_of_subtype::<{ lands::sub(Subtype::Fish) }>, statics::have_haste, "Fish you control have haste.")],
    block_rules: &[your_fish_cant_be_blocked_by_humans],
    foretell: Some(mana("{3}{U}{R}")),
    ..oracle::FROST_FAIR_LURE_FISH
};

pub static EXTRA: &[&CardDef] = &[&tokens::FISH, &tokens::TREASURE];
