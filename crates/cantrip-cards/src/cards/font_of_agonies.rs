use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever you pay life" (CR 119.4, 603.2): life its controller paid, for a cost or as a resolving spell or ability asked, never
/// life lost another way. `data[0]` is how much was paid, which is not what was lost where an effect replaced the loss (CR 118.11).
fn you_pay_life(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::LifeChange { player, paid, .. } if *player == me.controller && *paid > 0 => {
            Some(Fired { subject: Target::None, data: [*paid, 0] })
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::LIFE_CHANGE, you_pay_life),
            effects::that_many_counters_on_self::<{ CounterKind::Blood as usize }>,
            "Whenever you pay life, put that many blood counters on this enchantment.",
        ),
        ability(
            cost("{1}{B}").and(remove_counters(CounterKind::Blood, 4)),
            effects::destroy_first_target,
            "{1}{B}, Remove four blood counters from this enchantment: Destroy target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::FONT_OF_AGONIES
};
