//! Planning a run: which pipelines of a workspace it holds, and in what order.

use core::fmt;

use crate::workspace::{Pipeline, Workspace};

/// Why a run could not be planned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    /// Pipelines were asked for that the workspace does not hold.
    UnknownPipelines {
        /// What was asked for and names no pipeline of the workspace, as asked: each
        /// name once, in the order asked.
        names: Vec<String>,
    },
}

impl fmt::Display for PlanError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::UnknownPipelines { names } = self;
        let noun = if names.len() == 1 {
            "pipeline"
        } else {
            "pipelines"
        };
        write!(formatter, "unknown {noun} ")?;
        for (place, name) in names.iter().enumerate() {
            let separator = if place == 0 { "" } else { ", " };
            write!(formatter, "{separator}{name:?}")?;
        }
        Ok(())
    }
}

impl core::error::Error for PlanError {}

/// The pipelines of a run of `asked`, in the run's order: each pipeline asked for,
/// in the order asked, after the pipelines it depends on, in the order its
/// `depends_on` lists them. A pipeline is there once, however often it is asked for
/// or depended on.
///
/// # Errors
///
/// Returns [`PlanError::UnknownPipelines`] when `asked` names a pipeline that
/// `workspace` does not hold.
pub(super) fn pipelines_of_run<'workspace>(
    workspace: &'workspace Workspace,
    asked: &[&str],
) -> Result<Vec<&'workspace Pipeline>, PlanError> {
    let mut planning = Planning {
        workspace,
        order: Vec::new(),
        unknown: Vec::new(),
    };
    for &name in asked {
        planning.ask_for(name);
    }
    if planning.unknown.is_empty() {
        Ok(planning.order)
    } else {
        Err(PlanError::UnknownPipelines {
            names: planning.unknown,
        })
    }
}

/// The pipelines of a run, as planning gathers them from a workspace.
struct Planning<'workspace> {
    workspace: &'workspace Workspace,
    /// The pipelines gathered so far, each after the pipelines it depends on.
    order: Vec<&'workspace Pipeline>,
    /// What was asked for and names no pipeline of the workspace.
    unknown: Vec<String>,
}

impl<'workspace> Planning<'workspace> {
    /// Gathers the pipeline that `name` asks for, or keeps `name` as unknown.
    fn ask_for(&mut self, name: &str) {
        if let Some(pipeline) = self.workspace.pipeline(name) {
            self.gather(pipeline);
        } else if !self.unknown.iter().any(|unknown| unknown == name) {
            self.unknown.push(name.to_owned());
        }
    }

    /// Gathers `pipeline` after the pipelines it depends on, unless it is gathered
    /// already. The workspace holds no cycle among its pipelines, so this ends.
    fn gather(&mut self, pipeline: &'workspace Pipeline) {
        let mut gathered = self.order.iter();
        if gathered.any(|gathered| gathered.name() == pipeline.name()) {
            return;
        }
        let workspace = self.workspace;
        let depended_on = pipeline.depends_on().iter();
        for before in depended_on.filter_map(|name| workspace.pipeline(name.as_str())) {
            self.gather(before);
        }
        self.order.push(pipeline);
    }
}
