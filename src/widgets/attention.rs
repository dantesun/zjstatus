use std::collections::BTreeMap;

use crate::{
    attention::{AttentionConfig, render_with_tokens},
    config::ZellijState,
    render::FormattedPart,
};

use super::widget::{Click, ClickButton, Widget};

/// `{attention}`: how many panes of the whole session have each status, e.g.
/// "●1 ◐3". Empty when there is nothing to show.
pub struct AttentionWidget {
    config: AttentionConfig,
    format: Vec<FormattedPart>,
}

impl AttentionWidget {
    pub fn new(config: &BTreeMap<String, String>) -> Self {
        let format = config
            .get("attention_format")
            .map(String::as_str)
            .unwrap_or("{counts}");

        Self {
            config: AttentionConfig::new(config),
            format: FormattedPart::multiple_from_format_string(format, config),
        }
    }
}

impl Widget for AttentionWidget {
    fn process(&self, _name: &str, state: &ZellijState) -> String {
        let counts = self
            .config
            .total_counts_with_agent(&state.tabs, &state.panes, &state.agent, &state.agent_tabs);
        let count_parts = self.config.counts(&counts);
        if count_parts.is_empty() {
            return "".to_owned();
        }
        let icon = self.config.icon(&counts);

        self.format
            .iter()
            .map(|part| {
                render_with_tokens(
                    part,
                    &part.content,
                    &[("{counts}", &count_parts), ("{icon}", &icon)],
                )
            })
            .collect()
    }

    fn process_click(&self, _name: &str, _state: &ZellijState, _click: Click) {}
}

#[cfg(test)]
mod test {
    use super::*;
    use zellij_tile::prelude::{
        AttentionCounts, AttentionStatus, PaneAttention, PaneInfo, TabAttention, TabInfo,
    };

    fn pane(status: AttentionStatus) -> PaneInfo {
        PaneInfo {
            attention: PaneAttention {
                status,
                ..PaneAttention::default()
            },
            ..PaneInfo::default()
        }
    }

    /// One entry per tab: `(working, needs_you)` panes in that tab.
    fn state_of(tabs: &[(usize, usize)]) -> ZellijState {
        let mut state = ZellijState::default();
        for (position, (working, needs_you)) in tabs.iter().enumerate() {
            state.tabs.push(TabInfo {
                position,
                tab_id: position,
                ..TabInfo::default()
            });
            let mut panes: Vec<PaneInfo> = Vec::new();
            panes.extend((0..*working).map(|_| pane(AttentionStatus::Working)));
            panes.extend((0..*needs_you).map(|_| pane(AttentionStatus::NeedsYou)));
            if !panes.is_empty() {
                state.panes.panes.insert(position, panes);
            }
        }
        state
    }

    #[test]
    fn sums_all_tabs_and_is_empty_without_statuses() {
        let config = BTreeMap::from([("attention_format".to_owned(), " {counts} ".to_owned())]);
        let widget = AttentionWidget::new(&config);
        let base = FormattedPart::default();

        let busy = state_of(&[(1, 0), (2, 1)]);
        let idle = state_of(&[(0, 0)]);

        let expected = [" ", "●", "1", " ", "◐", "3", " "]
            .iter()
            .map(|text| base.format_string(text))
            .collect::<String>();
        assert_eq!(widget.process("attention", &busy), expected);
        assert_eq!(widget.process("attention", &idle), "");
    }
}
