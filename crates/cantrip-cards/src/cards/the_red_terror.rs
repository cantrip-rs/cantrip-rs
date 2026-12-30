use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a red source you control deals damage to one or more permanents and/or players" (CR 120.1, 603.2c): once for each source at
/// each time it deals damage, however many it damaged; its color and controller as the damage was dealt.
fn red_source_you_control_deals_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, controller, amount, kind, .. }
            if *amount > 0
                && *controller == me.controller
                && q.damage_colors(*source, kind.own_colors()).has(q.words(me.source).color(Color::Red)) =>
        {
            Fired::about(Target::Object(*source))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, red_source_you_control_deals_damage),
        effects::plus_one_counter_on_this,
        "Advanced Species \u{2014} Whenever a red source you control deals damage to one or more permanents and/or players, put a +1/+1 counter on The Red Terror.",
    )
    .sums_per_subject()],
    ..oracle::THE_RED_TERROR
};
