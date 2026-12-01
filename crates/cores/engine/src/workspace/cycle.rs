//! Cycles among the pipelines a configuration declares: pipelines that depend on
//! themselves through their `depends_on`.

use std::collections::{BTreeMap, BTreeSet};

use continual_vocabulary::Located;

use super::input::PipelineInput;
use super::problem::{Problem, ProblemKind};

/// The cycles among `pipelines`, each a [`ProblemKind::PipelineCycle`] at the
/// `depends_on` item that closes it.
///
/// The search takes the pipelines in the order of their names and follows each
/// `depends_on` in list order, so one configuration always gives the same problems. A
/// cycle is named from the first of its pipelines the search reaches, and a pipeline
/// that only leads into a cycle is no part of it. An item that names no pipeline of
/// `pipelines` is skipped.
pub(super) fn pipeline_cycles(pipelines: &BTreeMap<String, PipelineInput>) -> Vec<Problem> {
    let mut search = Search {
        pipelines,
        searched: BTreeSet::new(),
        path: Vec::new(),
        cycles: Vec::new(),
    };
    for (name, input) in pipelines {
        search.follow_from(name, input);
    }
    search.cycles
}

/// A depth-first search of the pipelines for cycles.
struct Search<'config> {
    pipelines: &'config BTreeMap<String, PipelineInput>,
    /// The pipelines whose `depends_on` the search has followed to the end.
    searched: BTreeSet<&'config str>,
    /// The pipelines the search is in, each depending on the next.
    path: Vec<&'config str>,
    cycles: Vec<Problem>,
}

impl<'config> Search<'config> {
    /// Follows every item of the `depends_on` of the pipeline `name`, unless the search
    /// has done so before.
    fn follow_from(&mut self, name: &'config str, input: &'config PipelineInput) {
        if self.searched.contains(name) {
            return;
        }
        self.path.push(name);
        for written in &input.depends_on {
            self.follow(written);
        }
        self.path.pop();
        self.searched.insert(name);
    }

    /// Records the cycle that `written` closes when it names a pipeline of the path,
    /// and otherwise goes on from the pipeline it names.
    fn follow(&mut self, written: &'config Located<String>) {
        let target = written.value.as_str();
        let mut cycle = self.path.iter().skip_while(|&&on_path| on_path != target);
        if let Some(pipeline) = cycle.next() {
            let kind = ProblemKind::PipelineCycle {
                pipeline: (*pipeline).to_owned(),
                through: cycle.map(|&name| name.to_owned()).collect(),
            };
            self.cycles.push(Problem {
                location: written.location.clone(),
                kind,
            });
        } else if let Some((name, input)) = self.pipelines.get_key_value(target) {
            self.follow_from(name, input);
        }
    }
}
