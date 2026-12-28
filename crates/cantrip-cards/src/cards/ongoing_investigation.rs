use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Investigate. You gain 2 life." (CR 701.16a, 119.3): one Clue, then 2 life.
fn investigate_and_gain_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)?;
    g.gain_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            |g, item| tokens::investigate(g, item.controller),
            "Whenever one or more creatures you control deal combat damage to a player, investigate.",
        )
        // One trigger for each player damaged, however many creatures hit them (CR 603.2c).
        .sums_per_subject(),
        ability(
            cost("{1}{G}").and(exile_from_graveyard_of(1, filters::creature)),
            investigate_and_gain_2,
            "{1}{G}, Exile a creature card from your graveyard: Investigate. You gain 2 life.",
        ),
    ],
    ..oracle::ONGOING_INVESTIGATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
