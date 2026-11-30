use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::DRAGON_YOU_CONTROL_ENTERS;
use cantrip_oracle as oracle;

/// "Whenever a Dragon you control enters, put a gold counter on this artifact." (CR 603.6a, 603.2c, 122.1): one trigger for
/// each Dragon, two entering together included, "Dragon" read through this card's words. "{T}, Remove a gold counter from this artifact: Draw a card." (CR 602.1,
/// 118.3): the counter is part of the cost, so with none the ability can't be activated. "{T}: Add one mana of any color."
/// is a mana ability (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            DRAGON_YOU_CONTROL_ENTERS,
            effects::counters_on_self::<{ CounterKind::Gold as usize }, 1>,
            "Whenever a Dragon you control enters, put a gold counter on this artifact.",
        ),
        ability(TAP.and(remove_counters(CounterKind::Gold, 1)), |g, item| effects::draw(g, item, 1), "{T}, Remove a gold counter from this artifact: Draw a card."),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    ..oracle::DRAGONS_HOARD
};
