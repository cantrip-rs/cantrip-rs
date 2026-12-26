use cantrip_api::*;
use cantrip_mechanics::{effects, library, select};
use cantrip_oracle as oracle;

/// "Whenever a source you control deals damage to another player" (CR 120.3, 603.2): any source its controller controls as it dealt the
/// damage, combat damage or not, to a player who is not that controller. Each source's damage is its own trigger (CR 603.2c), which
/// keeps its amount for "that many".
fn source_you_control_deals_damage_to_another_player(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { target: Target::Player(player), amount, controller, .. }
            if *amount > 0 && *controller == me.controller && *player != me.controller =>
        {
            Some(Fired { subject: Target::Player(*player), data: [*amount as u32, 0] })
        }
        _ => None,
    }
}

/// "Search your library for a nonland card with mana value X, reveal it, put it into your hand, then shuffle" (CR 701.23b): a quality, so
/// the search may find none. X is the number of theft counters removed to activate the ability (CR 107.3a).
fn search_nonland_card_with_mana_value_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::NONLAND_CARD.with(select::mana_value_exactly(item.x as u32)).called("nonland card with mana value X");
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, source_you_control_deals_damage_to_another_player),
            effects::that_many_counters_on_self::<{ CounterKind::Theft as usize }>,
            "Whenever a source you control deals damage to another player, put that many theft counters on this enchantment.",
        ),
        ability(
            cost("{2}{B}{B}").and(remove_any_number_of_counters(CounterKind::Theft)),
            search_nonland_card_with_mana_value_x,
            "{2}{B}{B}, Remove X theft counters from this enchantment: Search your library for a nonland card with mana value X, reveal it, put it into your hand, then shuffle.",
        ),
    ],
    ..oracle::NIGHT_DEALINGS
};
