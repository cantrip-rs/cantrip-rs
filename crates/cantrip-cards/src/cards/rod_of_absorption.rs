use cantrip_api::*;
use cantrip_mechanics::{choose, replacements, triggers};
use cantrip_oracle as oracle;

/// "You may cast any number of spells from among cards exiled with this artifact with total mana value X or less without paying
/// their mana costs" (CR 607.2b, 107.3a): X is the one announced for the cost, and the cards are found though the Rod, sacrificed to
/// pay it, is gone.
fn cast_any_number_within_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.exiled_with(g.linked(item));
    choose::cast_any_number_free_within(g, item.controller, item.object, cards, item.x, CastTerms::default(), |_| Purpose::CastFree)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::INSTANT_OR_SORCERY_SPELL_A_PLAYER_CASTS,
            replacements::exile_it_with_this_as_it_resolves,
            "Whenever a player casts an instant or sorcery spell, exile it instead of putting it into a graveyard as it resolves.",
        ),
        ability(cost("{X}").and(TAP).and(SACRIFICE_THIS), cast_any_number_within_x, "{X}, {T}, Sacrifice this artifact: You may cast any number of spells from among cards exiled with this artifact with total mana value X or less without paying their mana costs."),
    ],
    granted_replacements: &[replacements::EXILED_WITH_THIS_AS_IT_RESOLVES],
    ..oracle::ROD_OF_ABSORPTION
};
