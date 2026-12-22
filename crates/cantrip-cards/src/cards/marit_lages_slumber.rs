use cantrip_api::*;
use cantrip_mechanics::{effects, snow, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever Marit Lage's Slumber or another snow permanent you control enters" (CR 603.6a): its own entering, whatever it is then,
/// or another snow permanent's.
fn this_or_another_snow_permanent_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event).or_else(|| snow::another_snow_permanent_you_control_enters(q, me, event))
}

/// "If you control ten or more snow permanents" (CR 603.4): asked as the upkeep begins and again as the ability resolves.
fn ten_or_more_snow_permanents(q: &dyn Query, asker: &Asker) -> bool {
    snow::permanents_you_control(q, asker.controller) >= 10
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, this_or_another_snow_permanent_you_control_enters),
            |g, item| effects::scry(g, item, 1),
            "Whenever Marit Lage's Slumber or another snow permanent you control enters, scry 1.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            tokens::sacrifice_this_for_marit_lage,
            "At the beginning of your upkeep, if you control ten or more snow permanents, sacrifice Marit Lage's Slumber. If you do, create Marit Lage, a legendary 20/20 black Avatar creature token with flying and indestructible.",
        )
        .condition(ten_or_more_snow_permanents),
    ],
    ..oracle::MARIT_LAGES_SLUMBER
};

pub static EXTRA: &[&CardDef] = &[&tokens::MARIT_LAGE];
